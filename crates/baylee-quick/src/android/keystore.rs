use super::{Bool, GlobalRef, Int, JNIEnv, JObject, Object, Outcome, Result, Secret};
use jni::objects::JByteArray;

const PROVIDER: &str = "AndroidKeyStore";

const AUTH_BIOMETRIC_STRONG: i32 = 2; // KeyProperties, distinct from BiometricManager's mask.

fn store<'a>(env: &mut JNIEnv<'a>) -> Result<JObject<'a>> {
    let name = env.new_string(PROVIDER)?;
    let store = env
        .call_static_method(
            "java/security/KeyStore",
            "getInstance",
            "(Ljava/lang/String;)Ljava/security/KeyStore;",
            &[Object(&name)],
        )?
        .l()?;
    env.call_method(
        &store,
        "load",
        "(Ljava/security/KeyStore$LoadStoreParameter;)V",
        &[Object(&JObject::null())],
    )?;
    Ok(store)
}

pub fn delete(env: &mut JNIEnv, name: &str) -> Result<bool> {
    let store = store(env)?;
    let alias = env.new_string(name)?;
    let args = [Object(alias.as_ref())];
    if env
        .call_method(&store, "containsAlias", "(Ljava/lang/String;)Z", &args)?
        .z()?
    {
        env.call_method(&store, "deleteEntry", "(Ljava/lang/String;)V", &args)?;
    }
    env.call_method(&store, "containsAlias", "(Ljava/lang/String;)Z", &args)?
        .z()
}

fn generate<'a>(env: &mut JNIEnv<'a>, name: &str, strongbox: bool) -> Result<JObject<'a>> {
    let alias = env.new_string(name)?;
    let builder = env.new_object(
        "android/security/keystore/KeyGenParameterSpec$Builder",
        "(Ljava/lang/String;I)V",
        &[Object(&alias), Int(1 | 2)],
    )?; // encrypt | decrypt
    let mut set = |name: &str, kind: &str, args: &[jni::objects::JValue]| -> Result<()> {
        env.call_method(
            &builder,
            name,
            format!("({kind})Landroid/security/keystore/KeyGenParameterSpec$Builder;"),
            args,
        )?;
        Ok(())
    };
    set("setKeySize", "I", &[Int(2048)])?;
    set("setUserAuthenticationRequired", "Z", &[Bool(1)])?;
    set(
        "setUserAuthenticationParameters",
        "II",
        &[Int(0), Int(AUTH_BIOMETRIC_STRONG)],
    )?;
    set("setInvalidatedByBiometricEnrollment", "Z", &[Bool(1)])?;
    if strongbox {
        set("setIsStrongBoxBacked", "Z", &[Bool(1)])?;
    }
    for (name, value) in [
        ("setDigests", "SHA-256"),
        ("setEncryptionPaddings", "OAEPPadding"),
    ] {
        let text = env.new_string(value)?;
        let list = env.new_object_array(1, "java/lang/String", &text)?;
        env.call_method(
            &builder,
            name,
            "([Ljava/lang/String;)Landroid/security/keystore/KeyGenParameterSpec$Builder;",
            &[Object(&list)],
        )?;
    }
    let spec = env
        .call_method(
            builder,
            "build",
            "()Landroid/security/keystore/KeyGenParameterSpec;",
            &[],
        )?
        .l()?;
    let rsa = env.new_string("RSA")?;
    let provider = env.new_string(PROVIDER)?;
    let generator = env
        .call_static_method(
            "java/security/KeyPairGenerator",
            "getInstance",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/KeyPairGenerator;",
            &[Object(&rsa), Object(&provider)],
        )?
        .l()?;
    env.call_method(
        &generator,
        "initialize",
        "(Ljava/security/spec/AlgorithmParameterSpec;)V",
        &[Object(&spec)],
    )?;
    let pair = env
        .call_method(
            generator,
            "generateKeyPair",
            "()Ljava/security/KeyPair;",
            &[],
        )?
        .l()?;
    env.call_method(pair, "getPublic", "()Ljava/security/PublicKey;", &[])?
        .l()
}

// Android Keystore uses SHA-1 for MGF1 on API 30. Specify it on both
// sides so a public-key provider cannot quietly choose a different default.
fn cipher<'a>(env: &mut JNIEnv<'a>, mode: i32, key: &JObject) -> Result<JObject<'a>> {
    let alg = env.new_string("RSA/ECB/OAEPWithSHA-256AndMGF1Padding")?;
    let cipher = env
        .call_static_method(
            "javax/crypto/Cipher",
            "getInstance",
            "(Ljava/lang/String;)Ljavax/crypto/Cipher;",
            &[Object(&alg)],
        )?
        .l()?;
    let digest = env.new_string("SHA-256")?;
    let mgf = env.new_string("MGF1")?;
    let mask = env
        .get_static_field(
            "java/security/spec/MGF1ParameterSpec",
            "SHA1",
            "Ljava/security/spec/MGF1ParameterSpec;",
        )?
        .l()?;
    let source = env
        .get_static_field(
            "javax/crypto/spec/PSource$PSpecified",
            "DEFAULT",
            "Ljavax/crypto/spec/PSource$PSpecified;",
        )?
        .l()?;
    let spec=env.new_object("javax/crypto/spec/OAEPParameterSpec",
        "(Ljava/lang/String;Ljava/lang/String;Ljava/security/spec/AlgorithmParameterSpec;Ljavax/crypto/spec/PSource;)V",
        &[Object(&digest),Object(&mgf),Object(&mask),Object(&source)])?;
    env.call_method(
        &cipher,
        "init",
        "(ILjava/security/Key;Ljava/security/spec/AlgorithmParameterSpec;)V",
        &[Int(mode), Object(key), Object(&spec)],
    )?;
    Ok(cipher)
}

pub fn seal(
    env: &mut JNIEnv,
    activity: &GlobalRef,
    name: &str,
    secret: &[u8; 32],
) -> Result<Vec<u8>> {
    let pm = env
        .call_method(
            activity,
            "getPackageManager",
            "()Landroid/content/pm/PackageManager;",
            &[],
        )?
        .l()?;
    let feature = env.new_string("android.hardware.strongbox_keystore")?;
    let box_present = env
        .call_method(
            pm,
            "hasSystemFeature",
            "(Ljava/lang/String;)Z",
            &[Object(&feature)],
        )?
        .z()?;

    let public = match generate(env, name, box_present) {
        Ok(key) => key,
        Err(e) if box_present => {
            env.exception_clear()?;
            if delete(env, name)? {
                return Err(e);
            }
            generate(env, name, false)?
        }
        Err(e) => return Err(e),
    };
    let encrypt = cipher(env, 1, &public)?;
    let bytes = env.byte_array_from_slice(secret)?;
    let answer = env.call_method(encrypt, "doFinal", "([B)[B", &[Object(&bytes)]);
    if answer.is_err() {
        env.exception_clear()?;
    }
    env.set_byte_array_region(&bytes, 0, &[0; 32])?;
    env.convert_byte_array(JByteArray::from(answer?.l()?))
}

pub fn prepare(env: &mut JNIEnv, name: &str) -> Result<Option<GlobalRef>> {
    let store = store(env)?;
    let alias = env.new_string(name)?;
    let private = env
        .call_method(
            store,
            "getKey",
            "(Ljava/lang/String;[C)Ljava/security/Key;",
            &[Object(&alias), Object(&JObject::null())],
        )?
        .l()?;
    if private.is_null() {
        return Ok(None);
    }
    let decrypt = cipher(env, 2, &private)?;
    env.new_global_ref(decrypt).map(Some)
}

pub fn finish(
    env: &mut JNIEnv,
    decrypt: &GlobalRef,
    sealed: &[u8],
    result: &GlobalRef,
) -> Result<Outcome> {
    let kind = env
        .call_method(result, "getAuthenticationType", "()I", &[])?
        .i()?;
    let crypto = env
        .call_method(
            result,
            "getCryptoObject",
            "()Landroid/hardware/biometrics/BiometricPrompt$CryptoObject;",
            &[],
        )?
        .l()?;
    let returned = env
        .call_method(crypto, "getCipher", "()Ljavax/crypto/Cipher;", &[])?
        .l()?;

    // BiometricPrompt.AUTHENTICATION_RESULT_TYPE_BIOMETRIC
    if kind != 2 || !env.is_same_object(&returned, decrypt)? {
        return Ok(Outcome::Failed);
    }
    let bytes = env.byte_array_from_slice(sealed)?;
    let plain = JByteArray::from(
        env.call_method(returned, "doFinal", "([B)[B", &[Object(&bytes)])?
            .l()?,
    );
    let len = env.get_array_length(&plain)?;
    let value = env.convert_byte_array(&plain).map(zeroize::Zeroizing::new);
    if value.is_err() {
        env.exception_clear()?;
    }
    // RSA-2048 can return at most one modulus of plaintext.
    env.set_byte_array_region(
        &plain,
        0,
        &vec![0; usize::try_from(len).unwrap_or_default()],
    )?;
    Ok(value?
        .as_slice()
        .try_into()
        .map_or(Outcome::Failed, |bytes| {
            Outcome::Unsealed(Secret::copy(bytes))
        }))
}
