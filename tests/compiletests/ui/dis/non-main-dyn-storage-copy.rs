// build-pass
// compile-flags: -C llvm-args=--disassemble-entry=simple_store_cs
// normalize-stderr-test "OpLine .*\n" -> ""
// normalize-stderr-test "OpSource .*\n" -> ""
// normalize-stderr-test "%\\d+ = OpString .*\n" -> ""
// normalize-stderr-test "; Version: .*\n" -> ""
// normalize-stderr-test "; Generator: .*\n" -> ""
// normalize-stderr-test "; Bound: .*\n" -> ""
// normalize-stderr-test "; Schema: .*\n" -> ""

#![no_std]

use spirv_std::glam::UVec3;
use spirv_std::spirv;

#[spirv(compute(threads(64)))]
pub fn simple_store_cs(
    #[spirv(storage_buffer, descriptor_set = 0, binding = 0)] input: &[u32],
    #[spirv(storage_buffer, descriptor_set = 0, binding = 1)] output: &mut [u32],
    #[spirv(global_invocation_id)] global_id: UVec3,
) {
    let tid = global_id.x as usize;

    if tid < input.len() && tid < output.len() {
        output[tid] = input[tid];
    }
}
