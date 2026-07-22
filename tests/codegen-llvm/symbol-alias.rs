//@ compile-flags: -C no-prepopulate-passes
//@ edition: 2024

#![crate_type = "lib"]
#![feature(symbol_alias)]

// CHECK-DAG: @fn_alias = {{.*}}alias void (), ptr @real_fn
#[unsafe(no_mangle)]
#[unsafe(alias("fn_alias"))]
pub extern "C" fn real_fn() {}

// CHECK-DAG: @weak_fn_alias = {{.*}}weak{{.*}}alias void (), ptr @real_weak_fn
#[unsafe(no_mangle)]
#[unsafe(alias("weak_fn_alias", weak))]
pub extern "C" fn real_weak_fn() {}

// CHECK-DAG: @static_alias = {{.*}}alias i32, ptr @REAL_STATIC
#[unsafe(no_mangle)]
#[unsafe(alias("static_alias"))]
pub static REAL_STATIC: u32 = 7;
