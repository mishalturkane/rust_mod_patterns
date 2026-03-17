mod explicit;

mod facade;

fn main() {
    
    //explicit fn call
    explicit::demo::explicit_fn_call();
    
    //facade fn call
    facade::facade_fn_call();
    
}
