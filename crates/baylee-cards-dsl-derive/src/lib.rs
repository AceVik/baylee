//! `#[derive(Parts)]` for the types a card definition is written in.
//!
//! The trait, and why it is derived, stand in `baylee_cards_dsl::parts`. The
//! derive visits every field of every variant, so a type that carries a filter
//! cannot be left out by whoever adds it: a field whose type does not implement
//! the trait does not compile.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields, Ident, parse_macro_input};

/// Implements `Parts` by visiting every field.
///
/// `#[part(Name)]` on the type hands the value itself to the question first, as
/// `Part::Name`.
#[proc_macro_derive(Parts, attributes(part))]
pub fn parts(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn expand(input: &DeriveInput) -> syn::Result<TokenStream> {
    let name = &input.ident;
    let itself = input
        .attrs
        .iter()
        .find(|attr| attr.path().is_ident("part"))
        .map(syn::Attribute::parse_args::<Ident>)
        .transpose()?
        .map(|part| quote!(asks(crate::parts::Part::#part(self)) ||));
    let fields = match &input.data {
        Data::Struct(data) => {
            let (pattern, parts) = visit(&data.fields);
            quote!(let Self #pattern = self; #parts)
        }
        Data::Enum(data) => {
            let arms = data.variants.iter().map(|variant| {
                let ident = &variant.ident;
                let (pattern, parts) = visit(&variant.fields);
                quote!(Self::#ident #pattern => #parts,)
            });
            quote!(match self { #(#arms)* })
        }
        Data::Union(_) => {
            return Err(syn::Error::new_spanned(
                name,
                "a union has no parts to list",
            ));
        }
    };
    let (generics, arguments, bounds) = input.generics.split_for_impl();
    Ok(quote! {
        #[automatically_derived]
        impl #generics crate::parts::Parts for #name #arguments #bounds {
            fn any_part_within(
                &self,
                asks: &mut dyn FnMut(crate::parts::Part<'_>) -> bool,
                open: &crate::parts::Open<'_>,
            ) -> bool {
                #itself { #fields }
            }
        }
    })
}

/// The pattern that binds every field, and the question put to each of them.
fn visit(fields: &Fields) -> (TokenStream, TokenStream) {
    let bound: Vec<Ident> = (0..fields.len())
        .map(|n| format_ident!("part{n}"))
        .collect();
    let pattern = match fields {
        Fields::Named(named) => {
            let names = named.named.iter().map(|field| &field.ident);
            quote!({ #(#names: #bound),* })
        }
        Fields::Unnamed(_) => quote!((#(#bound),*)),
        Fields::Unit => TokenStream::new(),
    };
    (
        pattern,
        quote!(false #(|| crate::parts::Parts::any_part_within(#bound, asks, open))*),
    )
}
