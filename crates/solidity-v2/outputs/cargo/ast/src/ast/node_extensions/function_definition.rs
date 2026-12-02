use super::super::{FunctionDefinitionStruct, Type};

impl<'a> FunctionDefinitionStruct<'a> {
    /// Returns the type this function is dispatched through — external
    /// visibility, with `calldata` locations changed to `memory` — or `None`
    /// when nothing selects on it: an internal or private function, or a
    /// constructor, fallback or receive.
    pub fn externalized_type(&self) -> Option<Type<'a>> {
        let type_id = self
            .semantic()
            .binder()
            .externalized_type_of_function(self.semantic().types(), self.ir_node().id())?;
        Some(Type::create(type_id, self.semantic()))
    }
}
