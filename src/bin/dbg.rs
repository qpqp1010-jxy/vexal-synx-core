fn main() {
    let r = synx_tool::doctor::doctor(".");
    println!("doctor result: {:?}", r);
    let r2 = synx_tool::doctor::doctor(".\\examples");
    println!("doctor2 result: {:?}", r2);
    let r3 = synx_tool::doctor::doctor("examples");
    println!("doctor3 result: {:?}", r3);
}
