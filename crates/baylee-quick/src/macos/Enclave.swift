// PLATFORM(macos): synchronous C ABI. All buffers belong to the caller.
import CryptoKit
import Foundation
import LocalAuthentication
import Security

private typealias EnclaveKey = SecureEnclave.P256.KeyAgreement.PrivateKey
private let badBuffer: Int64 = -70001
private let missingError: Int64 = -70002

private func code(_ error: Error?) -> Int64 {
    guard let error else { return missingError }
    if case CryptoKitError.underlyingCoreCryptoError(let value) = error, value != 0 {
        return Int64(value)
    }
    let value = (error as NSError).code
    return value == 0 ? missingError : Int64(value)
}

@_cdecl("baylee_enclave_status")
public func status(_ flags: UnsafeMutablePointer<UInt32>?) -> Int64 {
    guard let flags else { return badBuffer }
    let context = LAContext()
    var error: NSError?
    let ready = context.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: &error)
    var touch = context.biometryType == .touchID
    var enrolled = ready || error?.code == LAError.biometryLockout.rawValue
    if #available(macOS 15, *), let sensor = LAEnvironment.currentUser.state.biometry {
        touch = sensor.biometryType == .touchID
        enrolled = sensor.isEnrolled
    }
    let enclave = SecureEnclave.isAvailable
    flags.pointee = (touch ? 1 : 0) | (enrolled ? 2 : 0) | (enclave ? 4 : 0)
    guard ready else { return code(error) }
    guard touch && enrolled else { return -70003 }
    return enclave ? 0 : -70004
}

// A zero return always means that the entire value was copied.
private func output(_ bytes: UnsafeMutablePointer<UInt8>?, _ capacity: UInt32,
                    _ length: UnsafeMutablePointer<UInt32>?,
                    _ body: () throws -> Data) -> Int64 {
    length?.pointee = 0
    guard let bytes, let length, capacity > 0 else { return badBuffer }
    do {
        let data = try body()
        guard let size = UInt32(exactly: data.count), size > 0, size <= capacity else {
            return badBuffer
        }
        data.copyBytes(to: bytes, count: data.count)
        length.pointee = size
        return 0
    } catch { return code(error) }
}

@_cdecl("baylee_enclave_create")
public func create(_ blob: UnsafeMutablePointer<UInt8>?, _ capacity: UInt32,
                   _ length: UnsafeMutablePointer<UInt32>?, _ point: UnsafeMutablePointer<UInt8>?,
                   _ pointCapacity: UInt32, _ pointLength: UnsafeMutablePointer<UInt32>?) -> Int64 {
    length?.pointee = 0
    pointLength?.pointee = 0
    guard let point, pointCapacity >= 65, let pointLength else { return badBuffer }
    var publicBytes = Data()
    let result = output(blob, capacity, length) {
        let context = LAContext()
        context.interactionNotAllowed = true
        var error: Unmanaged<CFError>?
        guard let acl = SecAccessControlCreateWithFlags(nil, kSecAttrAccessibleWhenUnlockedThisDeviceOnly,
                [.privateKeyUsage, .biometryCurrentSet], &error) else {
            if let error { throw error.takeRetainedValue() }
            throw NSError(domain: NSOSStatusErrorDomain, code: Int(errSecParam))
        }
        let key = try EnclaveKey(compactRepresentable: false, accessControl: acl,
                                 authenticationContext: context)
        publicBytes = key.publicKey.x963Representation
        return key.dataRepresentation
    }
    guard result == 0 else { return result }
    return output(point, pointCapacity, pointLength) { publicBytes }
}

// LocalAuthentication replies on a private queue. Only the callback writes the
// result, and the caller reads it after wait(). No C pointer escapes this call.
private final class Reply: @unchecked Sendable {
    let done = DispatchSemaphore(value: 0)
    var result = missingError
}

@_cdecl("baylee_enclave_exchange")
public func exchange(_ blob: UnsafePointer<UInt8>?, _ count: UInt32,
                     _ point: UnsafePointer<UInt8>?, _ pointSize: UInt32,
                     _ reason: UnsafePointer<UInt8>?, _ reasonSize: UInt32,
                     _ secret: UnsafeMutablePointer<UInt8>?, _ capacity: UInt32,
                     _ length: UnsafeMutablePointer<UInt32>?, _ flag: UnsafeRawPointer?,
                     _ cancelled: @convention(c) (UnsafeRawPointer?) -> Bool) -> Int64 {
    length?.pointee = 0
    guard let blob, (1...65536).contains(count), let point, pointSize == 65,
          let secret, capacity >= 32, let length, let flag,
          (1...256).contains(reasonSize) else { return badBuffer }
    do {
        let peer = try P256.KeyAgreement.PublicKey(x963Representation: Data(bytes: point, count: 65))
        let context = LAContext()
        defer { context.invalidate() }
        do {
            guard let reason, let text = String(bytes: UnsafeBufferPointer(start: reason, count: Int(reasonSize)),
                                               encoding: .utf8), !text.isEmpty, !text.utf8.contains(0)
            else { return badBuffer }
            context.localizedFallbackTitle = ""
            context.touchIDAuthenticationAllowableReuseDuration = 0
            let reply = Reply()
            if cancelled(flag) { return Int64(LAError.appCancel.rawValue) }
            context.evaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, localizedReason: text) {
                ok, error in
                reply.result = ok ? 0 : code(error)
                reply.done.signal()
            }
            while reply.done.wait(timeout: .now() + .milliseconds(50)) == .timedOut {
                if cancelled(flag) { return Int64(LAError.appCancel.rawValue) }
            }
            guard reply.result == 0 else { return reply.result }
        }
        // No implicit second prompt. The Enclave still enforces the key's own ACL.
        context.interactionNotAllowed = true
        let key = try EnclaveKey(dataRepresentation: Data(bytes: blob, count: Int(count)),
                                 authenticationContext: context)
        let shared = try key.sharedSecretFromKeyAgreement(with: peer)
        return shared.withUnsafeBytes { bytes in
            guard bytes.count == 32, let base = bytes.baseAddress else { return badBuffer }
            UnsafeMutableRawPointer(secret).copyMemory(from: base, byteCount: bytes.count)
            length.pointee = 32
            return 0
        }
    } catch { return code(error) }
}
