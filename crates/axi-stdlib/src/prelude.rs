use axi_api::runtime::{Args, Ctx, Setup, Result, Object, nfn};

pub fn loader(setup: &mut Setup) {
    setup
        .native_fn(nfn!("print", print))
        .native_fn(nfn!("println", println));
}

pub fn print(ctx: &mut Ctx, args: Args) -> Result<Object> {
    let output = args
        .iter()
        .map(|o| ctx.show(o))
        .collect::<Result<Vec<_>>>()?
        .join(" ");

    print!("{output}");
    Ok(Object::Nil)
}

pub fn println(ctx: &mut Ctx, args: Args) -> Result<Object> {
    print(ctx, args)?;
    println!();
    Ok(Object::Nil)
}
