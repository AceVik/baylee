//! The card a stream is made on: its functions, its queues and its memory.

use std::{
    ffi::{CStr, c_char, c_void},
    ptr::{null, null_mut},
    sync::{Arc, Mutex, PoisonError},
};

use vulkanalia_sys::{self as vk, Handle};

use crate::{
    Codec,
    encode::Refused,
    live::library::{Library, Which},
};

/// The system's answer as ours.
pub fn check(what: &'static str, answer: vk::Result) -> Result<(), Refused> {
    if answer == vk::Result::SUCCESS {
        Ok(())
    } else {
        Err(Refused {
            what,
            code: answer.as_raw(),
        })
    }
}

pub const fn missing(what: &'static str) -> Refused {
    Refused { what, code: 0 }
}

/// A list of functions, each with its type and its name.
macro_rules! functions {
    ($(#[$doc:meta])* $list:ident { $($name:ident: $kind:ident = $symbol:literal,)+ }) => {
        $(#[$doc])*
        pub struct $list { $(pub $name: vk::$kind,)+ }

        impl $list {
            /// # Safety
            /// `find` gives the function of the name it is asked for.
            unsafe fn load(find: impl Fn(&CStr) -> vk::PFN_vkVoidFunction) -> Option<Self> {
                // SAFETY: each type is the one this name has in Vulkan.
                Some(Self { $($name: unsafe {
                    std::mem::transmute::<unsafe extern "system" fn(), vk::$kind>(find($symbol)?)
                },)+ })
            }
        }
    };
}

functions! {
    /// Those of the whole system.
    Instance {
        cards: PFN_vkEnumeratePhysicalDevices = c"vkEnumeratePhysicalDevices",
        properties: PFN_vkGetPhysicalDeviceProperties = c"vkGetPhysicalDeviceProperties",
        memory: PFN_vkGetPhysicalDeviceMemoryProperties = c"vkGetPhysicalDeviceMemoryProperties",
        queues: PFN_vkGetPhysicalDeviceQueueFamilyProperties2 =
            c"vkGetPhysicalDeviceQueueFamilyProperties2",
        video: PFN_vkGetPhysicalDeviceVideoCapabilitiesKHR =
            c"vkGetPhysicalDeviceVideoCapabilitiesKHR",
        formats: PFN_vkGetPhysicalDeviceVideoFormatPropertiesKHR =
            c"vkGetPhysicalDeviceVideoFormatPropertiesKHR",
        open: PFN_vkCreateDevice = c"vkCreateDevice",
        find: PFN_vkGetDeviceProcAddr = c"vkGetDeviceProcAddr",
    }
}

functions! {
    /// Those of one card.
    Calls {
        drop: PFN_vkDestroyDevice = c"vkDestroyDevice",
        queue: PFN_vkGetDeviceQueue = c"vkGetDeviceQueue",
        rest: PFN_vkDeviceWaitIdle = c"vkDeviceWaitIdle",
        allocate: PFN_vkAllocateMemory = c"vkAllocateMemory",
        free: PFN_vkFreeMemory = c"vkFreeMemory",
        map: PFN_vkMapMemory = c"vkMapMemory",
        new_buffer: PFN_vkCreateBuffer = c"vkCreateBuffer",
        drop_buffer: PFN_vkDestroyBuffer = c"vkDestroyBuffer",
        buffer_needs: PFN_vkGetBufferMemoryRequirements = c"vkGetBufferMemoryRequirements",
        bind_buffer: PFN_vkBindBufferMemory = c"vkBindBufferMemory",
        new_image: PFN_vkCreateImage = c"vkCreateImage",
        drop_image: PFN_vkDestroyImage = c"vkDestroyImage",
        image_needs: PFN_vkGetImageMemoryRequirements = c"vkGetImageMemoryRequirements",
        bind_image: PFN_vkBindImageMemory = c"vkBindImageMemory",
        new_view: PFN_vkCreateImageView = c"vkCreateImageView",
        drop_view: PFN_vkDestroyImageView = c"vkDestroyImageView",
        new_pool: PFN_vkCreateCommandPool = c"vkCreateCommandPool",
        drop_pool: PFN_vkDestroyCommandPool = c"vkDestroyCommandPool",
        new_orders: PFN_vkAllocateCommandBuffers = c"vkAllocateCommandBuffers",
        begin: PFN_vkBeginCommandBuffer = c"vkBeginCommandBuffer",
        end: PFN_vkEndCommandBuffer = c"vkEndCommandBuffer",
        submit: PFN_vkQueueSubmit2 = c"vkQueueSubmit2",
        new_fence: PFN_vkCreateFence = c"vkCreateFence",
        drop_fence: PFN_vkDestroyFence = c"vkDestroyFence",
        wait: PFN_vkWaitForFences = c"vkWaitForFences",
        reset_fence: PFN_vkResetFences = c"vkResetFences",
        new_signal: PFN_vkCreateSemaphore = c"vkCreateSemaphore",
        drop_signal: PFN_vkDestroySemaphore = c"vkDestroySemaphore",
        new_query: PFN_vkCreateQueryPool = c"vkCreateQueryPool",
        drop_query: PFN_vkDestroyQueryPool = c"vkDestroyQueryPool",
        answers: PFN_vkGetQueryPoolResults = c"vkGetQueryPoolResults",
        reset_query: PFN_vkCmdResetQueryPool = c"vkCmdResetQueryPool",
        begin_query: PFN_vkCmdBeginQuery = c"vkCmdBeginQuery",
        end_query: PFN_vkCmdEndQuery = c"vkCmdEndQuery",
        barrier: PFN_vkCmdPipelineBarrier2 = c"vkCmdPipelineBarrier2",
        copy: PFN_vkCmdCopyBufferToImage = c"vkCmdCopyBufferToImage",
        new_video: PFN_vkCreateVideoSessionKHR = c"vkCreateVideoSessionKHR",
        drop_video: PFN_vkDestroyVideoSessionKHR = c"vkDestroyVideoSessionKHR",
        video_needs: PFN_vkGetVideoSessionMemoryRequirementsKHR =
            c"vkGetVideoSessionMemoryRequirementsKHR",
        bind_video: PFN_vkBindVideoSessionMemoryKHR = c"vkBindVideoSessionMemoryKHR",
        new_headers: PFN_vkCreateVideoSessionParametersKHR = c"vkCreateVideoSessionParametersKHR",
        drop_headers: PFN_vkDestroyVideoSessionParametersKHR =
            c"vkDestroyVideoSessionParametersKHR",
        headers: PFN_vkGetEncodedVideoSessionParametersKHR =
            c"vkGetEncodedVideoSessionParametersKHR",
        begin_video: PFN_vkCmdBeginVideoCodingKHR = c"vkCmdBeginVideoCodingKHR",
        end_video: PFN_vkCmdEndVideoCodingKHR = c"vkCmdEndVideoCodingKHR",
        control_video: PFN_vkCmdControlVideoCodingKHR = c"vkCmdControlVideoCodingKHR",
        encode: PFN_vkCmdEncodeVideoKHR = c"vkCmdEncodeVideoKHR",
    }
}

/// What Vulkan calls a codec here, and the extension that has it.
pub fn operation(codec: Codec) -> (vk::VideoCodecOperationFlagsKHR, &'static CStr) {
    match codec {
        Codec::Av1 => (
            vk::VideoCodecOperationFlagsKHR::ENCODE_AV1,
            c"VK_KHR_video_encode_av1",
        ),
        Codec::H265 => (
            vk::VideoCodecOperationFlagsKHR::ENCODE_H265,
            c"VK_KHR_video_encode_h265",
        ),
        Codec::H264 => (
            vk::VideoCodecOperationFlagsKHR::ENCODE_H264,
            c"VK_KHR_video_encode_h264",
        ),
    }
}

/// Vulkan itself.
struct System {
    /// The loader, which stays loaded.
    _library: Library,
    instance: vk::Instance,
    calls: Instance,
}

// SAFETY: the functions may be called from any thread, and the instance is
// only read: nothing but its end, which it never has, wants to be alone.
unsafe impl Send for System {}
// SAFETY: as above.
unsafe impl Sync for System {}

impl System {
    /// It is begun once and stays until the process ends. Each beginning loads
    /// every card's driver anew, and Linux has room for about twenty loads of
    /// NVIDIA's: what its threads keep for themselves is not given back.
    fn get() -> Result<&'static Self, Refused> {
        static ONE: Mutex<Option<&'static System>> = Mutex::new(None);
        let mut one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(system) = *one {
            return Ok(system);
        }
        let none = missing("a card with Vulkan");
        let library = Library::open(Which::Vulkan).ok_or(none)?;
        let root = library.symbol(c"vkGetInstanceProcAddr").ok_or(none)?;
        // SAFETY: the loader's entry has had this signature from the start, and
        // a library stays loaded.
        let (instance, calls) = unsafe {
            let root =
                std::mem::transmute::<*mut c_void, vk::PFN_vkGetInstanceProcAddr>(root.as_ptr());
            begin(root)?
        };
        let system = &*Box::leak(Box::new(Self {
            _library: library,
            instance,
            calls,
        }));
        *one = Some(system);
        Ok(system)
    }
}

/// An open card.
pub struct Card {
    pub system: &'static Instance,
    pub physical: vk::PhysicalDevice,
    pub device: vk::Device,
    pub calls: Calls,
    memory: vk::PhysicalDeviceMemoryProperties,
    /// Copies pictures, and the family it is of.
    pub copier: (vk::Queue, u32),
    /// Codes them.
    pub coder: (vk::Queue, u32),
}

// SAFETY: the functions may be called from any thread, and what has to be used
// by one at a time (queues, memory) is reached through the one session that
// has this card. Its two queues may be one and the same; that session uses them
// one after the other.
unsafe impl Send for Card {}
// SAFETY: as above; nothing in here changes once it is made.
unsafe impl Sync for Card {}

impl Drop for Card {
    fn drop(&mut self) {
        // SAFETY: whatever was made of the device holds this card, so it is
        // gone by now, and the device is given back once.
        unsafe {
            (self.calls.rest)(self.device);
            (self.calls.drop)(self.device, null());
        }
    }
}

impl Card {
    /// The first card that makes this kind of stream.
    pub fn open(codec: Codec) -> Result<Arc<Self>, Refused> {
        let System {
            instance, calls, ..
        } = System::get()?;
        let (instance, system) = (*instance, calls);
        let mut cards = [vk::PhysicalDevice::null(); 8];
        let mut many = cards.len() as u32;
        // SAFETY: room for so many; what does not fit is left out.
        unsafe { (system.cards)(instance, &raw mut many, cards.as_mut_ptr()) };
        let (physical, families) = cards[..(many as usize).min(cards.len())]
            .iter()
            .find_map(|card| Some((*card, families(system, *card, codec)?)))
            .ok_or(missing("a card that makes this kind of stream"))?;
        let (device, calls) = device(system, physical, codec, families)?;
        let (copier, coder) = families;
        let mut memory = vk::PhysicalDeviceMemoryProperties::default();
        let (mut copies, mut codes) = (vk::Queue::null(), vk::Queue::null());
        // SAFETY: a card of this instance, and queues the device was opened
        // with.
        unsafe {
            (system.memory)(physical, &raw mut memory);
            (calls.queue)(device, copier, 0, &raw mut copies);
            (calls.queue)(device, coder, 0, &raw mut codes);
        }
        Ok(Arc::new(Self {
            system,
            physical,
            device,
            calls,
            memory,
            copier: (copies, copier),
            coder: (codes, coder),
        }))
    }

    /// Memory for something that needs this, the first kind that is all of
    /// one of `wishes`.
    fn memory(
        &self,
        needs: &vk::MemoryRequirements,
        wishes: &[vk::MemoryPropertyFlags],
    ) -> Result<vk::DeviceMemory, Refused> {
        let kinds = &self.memory.memory_types[..self.memory.memory_type_count as usize];
        let kind = wishes.iter().find_map(|wish| {
            (0..).zip(kinds).find_map(|(at, kind): (u32, _)| {
                let fits = needs.memory_type_bits & 1 << at != 0;
                (fits && kind.property_flags.contains(*wish)).then_some(at)
            })
        });
        let wish = vk::MemoryAllocateInfo {
            allocation_size: needs.size,
            memory_type_index: kind.ok_or(missing("memory"))?,
            ..Default::default()
        };
        let mut memory = vk::DeviceMemory::null();
        // SAFETY: a structure and a place that live until the call returns.
        check("memory", unsafe {
            (self.calls.allocate)(self.device, &raw const wish, null(), &raw mut memory)
        })?;
        Ok(memory)
    }
}

/// Begins with Vulkan, which has the loader's functions.
///
/// # Safety
/// `root` is the entry of a loader that stays loaded.
unsafe fn begin(root: vk::PFN_vkGetInstanceProcAddr) -> Result<(vk::Instance, Instance), Refused> {
    let none = missing("a card with Vulkan");
    let about = vk::ApplicationInfo {
        api_version: vk::make_version(1, 3, 0),
        ..Default::default()
    };
    let wish = vk::InstanceCreateInfo {
        application_info: &raw const about,
        ..Default::default()
    };
    let mut instance = vk::Instance::null();
    // SAFETY: the functions by their names; the structures live until the
    // call returns. An instance whose functions are not all there is given
    // back, and nothing was made of it.
    unsafe {
        let create = root(vk::Instance::null(), c"vkCreateInstance".as_ptr()).ok_or(none)?;
        let create =
            std::mem::transmute::<unsafe extern "system" fn(), vk::PFN_vkCreateInstance>(create);
        check("Vulkan", create(&raw const wish, null(), &raw mut instance))?;
        let find = |name: &CStr| root(instance, name.as_ptr());
        if let Some(system) = Instance::load(find) {
            return Ok((instance, system));
        }
        if let Some(drop) = find(c"vkDestroyInstance") {
            let drop =
                std::mem::transmute::<unsafe extern "system" fn(), vk::PFN_vkDestroyInstance>(drop);
            drop(instance, null());
        }
    }
    Err(none)
}

/// The queue that copies and the one that makes this kind of stream.
fn families(system: &Instance, card: vk::PhysicalDevice, codec: Codec) -> Option<(u32, u32)> {
    let mut properties = vk::PhysicalDeviceProperties::default();
    let mut video = [vk::QueueFamilyVideoPropertiesKHR::default(); 16];
    let mut all = [vk::QueueFamilyProperties2::default(); 16];
    for (one, video) in all.iter_mut().zip(&mut video) {
        one.next = (&raw mut *video).cast();
    }
    let mut many = all.len() as u32;
    // SAFETY: room for so many, each with a second part that outlives the call.
    unsafe {
        (system.properties)(card, &raw mut properties);
        if properties.api_version < vk::make_version(1, 3, 0) {
            return None;
        }
        (system.queues)(card, &raw mut many, all.as_mut_ptr());
    }
    let kinds = all[..(many as usize).min(all.len())]
        .iter()
        .map(|one| one.queue_family_properties.queue_flags);
    let kinds: Vec<_> = (0..).zip(kinds).collect();
    let coder = kinds.iter().find(|(at, kind)| {
        kind.contains(vk::QueueFlags::VIDEO_ENCODE_KHR)
            && video[*at as usize]
                .video_codec_operations
                .contains(operation(codec).0)
    })?;
    // One beside the one that draws, if there is one.
    let copies = |kind: vk::QueueFlags| kind.intersects(vk::QueueFlags::COMPUTE);
    let draws = |kind: vk::QueueFlags| kind.intersects(vk::QueueFlags::GRAPHICS);
    let copier = kinds
        .iter()
        .find(|(_, kind)| copies(*kind) && !draws(*kind))
        .or_else(|| kinds.iter().find(|(_, kind)| copies(*kind)))?;
    Some((copier.0, coder.0))
}

/// What a device is asked for: one queue of each family. Both jobs may have
/// the same family, which may be named only once. They share the queue then.
fn queues((copier, coder): (u32, u32), first: &f32) -> Vec<vk::DeviceQueueCreateInfo> {
    let mut families = vec![copier, coder];
    families.dedup();
    let queue = |family| vk::DeviceQueueCreateInfo {
        queue_family_index: family,
        queue_count: 1,
        queue_priorities: &raw const *first,
        ..Default::default()
    };
    families.into_iter().map(queue).collect()
}

fn device(
    system: &Instance,
    card: vk::PhysicalDevice,
    codec: Codec,
    families: (u32, u32),
) -> Result<(vk::Device, Calls), Refused> {
    let first = 1.0f32;
    let queues = queues(families, &first);
    let names: [*const c_char; 3] = [
        c"VK_KHR_video_queue".as_ptr(),
        c"VK_KHR_video_encode_queue".as_ptr(),
        operation(codec).1.as_ptr(),
    ];
    let mut av1 = vk::PhysicalDeviceVideoEncodeAV1FeaturesKHR {
        video_encode_av1: vk::TRUE,
        ..Default::default()
    };
    let mut modern = vk::PhysicalDeviceVulkan13Features {
        synchronization2: vk::TRUE,
        next: if codec == Codec::Av1 {
            (&raw mut av1).cast()
        } else {
            null_mut()
        },
        ..Default::default()
    };
    let wish = vk::DeviceCreateInfo {
        next: (&raw mut modern).cast(),
        queue_create_info_count: queues.len() as u32,
        queue_create_infos: queues.as_ptr(),
        enabled_extension_count: names.len() as u32,
        enabled_extension_names: names.as_ptr(),
        ..Default::default()
    };
    let mut device = vk::Device::null();
    // SAFETY: everything the structures point to lives until the call
    // returns. A device whose functions are not all there is given back.
    unsafe {
        check(
            "the card",
            (system.open)(card, &raw const wish, null(), &raw mut device),
        )?;
        let find = |name: &CStr| (system.find)(device, name.as_ptr());
        if let Some(calls) = Calls::load(find) {
            return Ok((device, calls));
        }
        if let Some(drop) = find(c"vkDestroyDevice") {
            let drop =
                std::mem::transmute::<unsafe extern "system" fn(), vk::PFN_vkDestroyDevice>(drop);
            drop(device, null());
        }
    }
    Err(missing("the card's functions"))
}

/// Something that was made of a device.
enum Thing {
    Memory(vk::DeviceMemory),
    Buffer(vk::Buffer),
    Image(vk::Image),
    View(vk::ImageView),
    Pool(vk::CommandPool),
    Fence(vk::Fence),
    Signal(vk::Semaphore),
    Query(vk::QueryPool),
    Video(vk::VideoSessionKHR),
    Headers(vk::VideoSessionParametersKHR),
}

/// Everything that was made for one size, given back together and the last one
/// first.
pub struct Things {
    pub card: Arc<Card>,
    all: Vec<Thing>,
}

impl Drop for Things {
    fn drop(&mut self) {
        let (device, calls) = (self.card.device, &self.card.calls);
        // SAFETY: the device of this card, whose queues only its session uses.
        let rests = unsafe { (calls.rest)(device) };
        if !matches!(rests, vk::Result::SUCCESS | vk::Result::ERROR_DEVICE_LOST) {
            // Something may still run, so all of it stays, and the card too.
            self.all.clear();
            std::mem::forget(self.card.clone());
            return;
        }
        // SAFETY: nothing runs any more, or the device is lost, and then it may
        // be given back as well. Each is given back once, after what was made
        // of it.
        unsafe {
            for thing in self.all.drain(..).rev() {
                match thing {
                    Thing::Memory(one) => (calls.free)(device, one, null()),
                    Thing::Buffer(one) => (calls.drop_buffer)(device, one, null()),
                    Thing::Image(one) => (calls.drop_image)(device, one, null()),
                    Thing::View(one) => (calls.drop_view)(device, one, null()),
                    Thing::Pool(one) => (calls.drop_pool)(device, one, null()),
                    Thing::Fence(one) => (calls.drop_fence)(device, one, null()),
                    Thing::Signal(one) => (calls.drop_signal)(device, one, null()),
                    Thing::Query(one) => (calls.drop_query)(device, one, null()),
                    Thing::Video(one) => (calls.drop_video)(device, one, null()),
                    Thing::Headers(one) => (calls.drop_headers)(device, one, null()),
                }
            }
        }
    }
}

/// Memory that both the card and we reach.
#[derive(Clone, Copy)]
pub struct Shared {
    pub buffer: vk::Buffer,
    pub base: *mut u8,
    pub len: usize,
}

/// Creates one thing by a function that takes a wish and a place.
macro_rules! create {
    ($self:ident, $call:ident, $kind:ident, $wish:expr, $what:literal) => {{
        let wish = $wish;
        let mut made = Handle::null();
        // SAFETY: a structure whose parts live until the call returns, and a
        // place for what is made.
        check($what, unsafe {
            ($self.card.calls.$call)($self.card.device, &raw const wish, null(), &raw mut made)
        })?;
        $self.all.push(Thing::$kind(made));
        made
    }};
}

impl Things {
    pub fn new(card: Arc<Card>) -> Self {
        Self {
            card,
            all: Vec::new(),
        }
    }

    /// A buffer that we reach. `read` is for what the card writes.
    pub fn shared(
        &mut self,
        len: u64,
        usage: vk::BufferUsageFlags,
        next: *const c_void,
        read: bool,
    ) -> Result<Shared, Refused> {
        let wish = vk::BufferCreateInfo {
            next,
            size: len,
            usage,
            ..Default::default()
        };
        let buffer = create!(self, new_buffer, Buffer, wish, "memory");
        let calls = &self.card.calls;
        let mut needs = vk::MemoryRequirements::default();
        // SAFETY: a buffer of this device.
        unsafe { (calls.buffer_needs)(self.card.device, buffer, &raw mut needs) };
        let plain = vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT;
        let quick = vk::MemoryPropertyFlags::HOST_CACHED;
        let wishes: &[_] = if read {
            &[plain | quick, plain]
        } else {
            &[plain]
        };
        let memory = self.card.memory(&needs, wishes)?;
        // In this order the buffer goes before its memory.
        self.all.insert(self.all.len() - 1, Thing::Memory(memory));
        let calls = &self.card.calls;
        let mut base = null_mut();
        // SAFETY: memory as large as the buffer needs, mapped whole until it
        // is freed.
        unsafe {
            check(
                "memory",
                (calls.bind_buffer)(self.card.device, buffer, memory, 0),
            )?;
            check(
                "memory",
                (calls.map)(
                    self.card.device,
                    memory,
                    0,
                    vk::WHOLE_SIZE,
                    vk::MemoryMapFlags::empty(),
                    &raw mut base,
                ),
            )?;
        }
        Ok(Shared {
            buffer,
            base: base.cast(),
            len: usize::try_from(len).map_err(|_| missing("memory"))?,
        })
    }

    /// Pictures in the card's own memory, and a view of each.
    pub fn images(
        &mut self,
        wish: &vk::ImageCreateInfo,
    ) -> Result<(vk::Image, Vec<vk::ImageView>), Refused> {
        let image = create!(self, new_image, Image, *wish, "a picture's memory");
        let mut needs = vk::MemoryRequirements::default();
        // SAFETY: an image of this device.
        unsafe { (self.card.calls.image_needs)(self.card.device, image, &raw mut needs) };
        let own = [
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
            vk::MemoryPropertyFlags::empty(),
        ];
        let memory = self.card.memory(&needs, &own)?;
        self.all.insert(self.all.len() - 1, Thing::Memory(memory));
        // SAFETY: memory as large as the image needs.
        check("a picture's memory", unsafe {
            (self.card.calls.bind_image)(self.card.device, image, memory, 0)
        })?;
        let mut views = Vec::new();
        for layer in 0..wish.array_layers {
            let usage = vk::ImageViewUsageCreateInfo {
                usage: wish.usage & !vk::ImageUsageFlags::TRANSFER_DST,
                ..Default::default()
            };
            let wish = vk::ImageViewCreateInfo {
                next: (&raw const usage).cast(),
                image,
                view_type: vk::ImageViewType::_2D,
                format: wish.format,
                subresource_range: range(layer, 1),
                ..Default::default()
            };
            views.push(create!(self, new_view, View, wish, "a picture's memory"));
        }
        Ok((image, views))
    }

    /// Two lists of orders, one for each queue.
    pub fn orders(&mut self) -> Result<[vk::CommandBuffer; 2], Refused> {
        let mut orders = [vk::CommandBuffer::null(); 2];
        for (orders, family) in orders
            .iter_mut()
            .zip([self.card.copier.1, self.card.coder.1])
        {
            let wish = vk::CommandPoolCreateInfo {
                flags: vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER,
                queue_family_index: family,
                ..Default::default()
            };
            let pool = create!(self, new_pool, Pool, wish, "orders");
            let wish = vk::CommandBufferAllocateInfo {
                command_pool: pool,
                level: vk::CommandBufferLevel::PRIMARY,
                command_buffer_count: 1,
                ..Default::default()
            };
            // SAFETY: a pool of this device, and room for the one asked for.
            // It goes with its pool.
            check("orders", unsafe {
                (self.card.calls.new_orders)(self.card.device, &raw const wish, orders)
            })?;
        }
        Ok(orders)
    }

    pub fn fence(&mut self) -> Result<vk::Fence, Refused> {
        let wish = vk::FenceCreateInfo::default();
        Ok(create!(self, new_fence, Fence, wish, "a fence"))
    }

    pub fn signal(&mut self) -> Result<vk::Semaphore, Refused> {
        let wish = vk::SemaphoreCreateInfo::default();
        Ok(create!(self, new_signal, Signal, wish, "a signal"))
    }

    pub fn query(&mut self, wish: vk::QueryPoolCreateInfo) -> Result<vk::QueryPool, Refused> {
        Ok(create!(self, new_query, Query, wish, "a query"))
    }

    pub fn headers(
        &mut self,
        wish: vk::VideoSessionParametersCreateInfoKHR,
    ) -> Result<vk::VideoSessionParametersKHR, Refused> {
        Ok(create!(self, new_headers, Headers, wish, "these headers"))
    }

    /// The encoder itself, with its memory.
    pub fn video(
        &mut self,
        wish: vk::VideoSessionCreateInfoKHR,
    ) -> Result<vk::VideoSessionKHR, Refused> {
        let video = create!(self, new_video, Video, wish, "these settings");
        let mut all = [vk::VideoSessionMemoryRequirementsKHR::default(); 16];
        let mut many = all.len() as u32;
        // SAFETY: room for so many.
        check("memory", unsafe {
            (self.card.calls.video_needs)(self.card.device, video, &raw mut many, all.as_mut_ptr())
        })?;
        let own = [
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
            vk::MemoryPropertyFlags::empty(),
        ];
        let mut binds = Vec::new();
        for needs in &all[..(many as usize).min(all.len())] {
            let memory = self.card.memory(&needs.memory_requirements, &own)?;
            self.all.insert(self.all.len() - 1, Thing::Memory(memory));
            binds.push(vk::BindVideoSessionMemoryInfoKHR {
                memory_bind_index: needs.memory_bind_index,
                memory,
                memory_size: needs.memory_requirements.size,
                ..Default::default()
            });
        }
        // SAFETY: each has memory of the size and kind it asked for.
        check("memory", unsafe {
            (self.card.calls.bind_video)(
                self.card.device,
                video,
                binds.len() as u32,
                binds.as_ptr(),
            )
        })?;
        Ok(video)
    }
}

/// Some layers of a picture, with its light and its colours.
pub const fn range(first: u32, many: u32) -> vk::ImageSubresourceRange {
    vk::ImageSubresourceRange {
        aspect_mask: vk::ImageAspectFlags::COLOR,
        base_mip_level: 0,
        level_count: 1,
        base_array_layer: first,
        layer_count: many,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    /// One family is asked for once, whatever it has to do.
    #[test]
    fn a_family_is_named_once() {
        let names = |families| -> Vec<_> {
            let queues = queues(families, &1.);
            queues.iter().map(|one| one.queue_family_index).collect()
        };
        assert_eq!(names((2, 3)), [2, 3]);
        assert_eq!(names((3, 3)), [3]);
    }

    /// A Vulkan that lacks what we need is given back.
    #[test]
    fn a_vulkan_without_our_functions_is_given_back() {
        static OPEN: AtomicU32 = AtomicU32::new(0);

        unsafe extern "system" fn create(
            _: *const vk::InstanceCreateInfo,
            _: *const vk::AllocationCallbacks,
            made: *mut vk::Instance,
        ) -> vk::Result {
            OPEN.fetch_add(1, Ordering::Relaxed);
            // SAFETY: the caller's place for one.
            unsafe { *made = vk::Instance::from_raw(7) };
            vk::Result::SUCCESS
        }
        unsafe extern "system" fn drop(made: vk::Instance, _: *const vk::AllocationCallbacks) {
            assert_eq!(made.as_raw(), 7);
            OPEN.fetch_sub(1, Ordering::Relaxed);
        }
        unsafe extern "system" fn root(
            _: vk::Instance,
            name: *const c_char,
        ) -> vk::PFN_vkVoidFunction {
            // SAFETY: a name that ends with a zero, and the functions have the
            // types of these names.
            unsafe {
                match CStr::from_ptr(name).to_bytes() {
                    b"vkCreateInstance" => Some(std::mem::transmute::<
                        vk::PFN_vkCreateInstance,
                        unsafe extern "system" fn(),
                    >(create)),
                    b"vkDestroyInstance" => Some(std::mem::transmute::<
                        vk::PFN_vkDestroyInstance,
                        unsafe extern "system" fn(),
                    >(drop)),
                    _ => None,
                }
            }
        }

        // SAFETY: an entry that stays.
        assert!(unsafe { begin(root) }.is_err());
        assert_eq!(OPEN.load(Ordering::Relaxed), 0);
    }
}
