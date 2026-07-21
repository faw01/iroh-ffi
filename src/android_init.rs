

use std::sync::Once;

static INIT: Once = Once::new();

#[unsafe(no_mangle)]
pub extern "system" fn Java_computer_iroh_IrohAndroid_installAndroidContext<'local>(
    mut env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    context: jni::objects::JObject<'local>,
) {
    INIT.call_once(|| {
        env.with_env(|env| -> jni::errors::Result<()> {
            let java_vm = env.get_java_vm()?;
            let global_ref = env.new_global_ref(&context)?;
            unsafe {
                ndk_context::initialize_android_context(
                    java_vm.get_raw() as *mut std::ffi::c_void,
                    global_ref.as_obj().as_raw() as *mut std::ffi::c_void,
                );
            }


            std::mem::forget(global_ref);
            Ok(())
        })
        .resolve::<jni::errors::LogErrorAndDefault>();
    });
}
