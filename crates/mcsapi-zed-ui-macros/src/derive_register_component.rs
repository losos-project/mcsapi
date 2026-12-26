use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

pub fn derive_register_component(input: TokenStream) -> TokenStream {
    let name = parse_macro_input!(input as DeriveInput).ident;
    let expanded = quote! {
        const _: () = {
            struct AssertComponent<T: component::Component>(::std::marker::PhantomData<T>);
            let _ = AssertComponent::<#name>(::std::marker::PhantomData);

            fn register() {
                component::register_component::<#name>();
            }

            component::__private::inventory::submit! {
                component::ComponentFn::new(register)
            }
        };
    };
    expanded.into()
}
