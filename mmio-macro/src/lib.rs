use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields, Meta, parse_macro_input};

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
            fn #field_name(self) -> mmio::Mmio<#field_type>;
        });
        impl_methods.push(quote! {
            fn #field_name(self) -> mmio::Mmio<#field_type> {
                mmio::Mmio(unsafe { core::ptr::addr_of_mut!((*self.0).#field_name) })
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

#[proc_macro_derive(MmioReadWrite)]
pub fn derive_mmio_read_write(input: TokenStream) -> TokenStream {
    let mut read = derive_mmio_read(input.clone());
    let write = derive_mmio_write(input);
    read.extend(write);
    read
}

struct AccessStrategy {
    raw_ty: proc_macro2::TokenStream,
    from_expr: proc_macro2::TokenStream,
    into_expr: proc_macro2::TokenStream,
}

#[proc_macro_derive(MmioRead)]
pub fn derive_mmio_read(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let strategy = access_strategy(&input);
    let raw_ty = strategy.raw_ty;
    let from_expr = strategy.from_expr;

    let result = quote! {
        impl mmio::MmioReadable for #name {
            unsafe fn read(ptr: *const Self) -> Self {
                let raw = (ptr as *const #raw_ty).read_volatile();
                #from_expr
            }
        }
    };

    TokenStream::from(result)
}

#[proc_macro_derive(MmioWrite)]
pub fn derive_mmio_write(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let strategy = access_strategy(&input);
    let raw_ty = strategy.raw_ty;
    let into_expr = strategy.into_expr;

    let result = quote! {
        impl mmio::MmioWriteable for #name {
            unsafe fn write(ptr: *mut Self, val: Self) {
                let raw: #raw_ty = { #into_expr };
                (ptr as *mut #raw_ty).write_volatile(raw);
            }
        }
    };

    TokenStream::from(result)
}

fn access_strategy(input: &DeriveInput) -> AccessStrategy {
    // Case bitbybit struct
    if let Option::Some(attr) = input
        .attrs
        .iter()
        .find(|attr| attr.path().is_ident("bitfield"))
    {
        let mut raw_ty = quote!(u32);
        if let Meta::List(list) = &attr.meta {
            let ty_str = list.tokens.to_string();
            if ty_str.contains("u8") {
                raw_ty = quote!(u8);
            } else if ty_str.contains("u16") {
                raw_ty = quote!(u16);
            } else if ty_str.contains("u32") {
                raw_ty = quote!(u32);
            } else if ty_str.contains("u64") {
                raw_ty = quote!(u64);
            } else if ty_str.contains("u128") {
                raw_ty = quote!(u128);
            }

            return AccessStrategy {
                raw_ty,
                from_expr: quote!(Self::new_with_raw_value(raw)),
                into_expr: quote!(val.raw_value()),
            };
        }
    }

    // Case tuple struct
    if let Data::Struct(data) = &input.data {
        if let Fields::Unnamed(fields) = &data.fields {
            let inner_ty = &fields.unnamed.first().unwrap().ty;
            return AccessStrategy {
                raw_ty: quote!(#inner_ty),
                from_expr: quote!(Self(raw)),
                into_expr: quote!(val.0),
            };
        }
    }

    panic!("Bilge struct or transparent tuple struct is required.")
}
