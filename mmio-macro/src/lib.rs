use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields, parse_macro_input};

#[proc_macro_derive(Mmio)]
pub fn derive_mmio(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let Data::Struct(struct_data) = input.data else {
        panic!("Mmio can only be derived for structs")
    };
    let Fields::Named(fields) = struct_data.fields else {
        panic!("Mmio requires named fields")
    };

    let mut trait_methods = Vec::new();
    let mut impl_methods = Vec::new();

    for field in fields.named {
        // Skip fields starting with an underscore
        let field_name = field.ident.unwrap();
        if field_name.to_string().starts_with("_") {
            continue;
        }

        let field_type = field.ty;
        trait_methods.push(quote! {
            unsafe fn #field_name(self) -> Mmio<#field_type>;
        });
        impl_methods.push(quote! {
            unsafe fn #field_name(self) -> Mmio<#field_type> {
                Mmio(unsafe { &raw mut (*self.0).#field_name })
            }
        });
    }

    let struct_name = &input.ident;
    let trait_name = format_ident!("Mmio{}", struct_name);
    let result = quote! {
        pub trait #trait_name {
            #(#trait_methods)*
        }

        impl #trait_name for Mmio<#struct_name> {
            #(#impl_methods)*
        }
    };

    TokenStream::from(result)
}
