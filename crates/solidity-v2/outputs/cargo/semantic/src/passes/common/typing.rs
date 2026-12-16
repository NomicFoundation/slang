use crate::binder::{Binder, Definition};
use crate::types::{ArrayType, FixedSizeArrayType, StructType, Type, TypeId, TypeRegistry};

/// Whether a value of `type_id` holds a mapping, which only lives in
/// storage.
pub(crate) fn contains_mapping(binder: &Binder, types: &TypeRegistry, type_id: TypeId) -> bool {
    match types.get_type_by_id(type_id) {
        Type::Mapping(_) => true,
        Type::Struct(StructType { definition_id, .. }) => matches!(
            binder.find_definition_by_id(*definition_id),
            Some(Definition::Struct(definition)) if definition.contains_mapping
        ),
        Type::Array(ArrayType { element_type, .. })
        | Type::FixedSizeArray(FixedSizeArrayType { element_type, .. }) => {
            contains_mapping(binder, types, *element_type)
        }
        _ => false,
    }
}
