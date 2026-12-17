// SPDX-License-Identifier: MIT
pragma solidity *;

interface IBase {
    function foo() external;
}

abstract contract Base is IBase {
    function foo() public virtual override {}
}

abstract contract Middle is IBase, Base {}

// Before 0.8.12 `Middle` only passes on the external `IBase.foo`, from the
// base listed first. From 0.8.12 it also passes on the public `Base.foo`,
// which `Derived.foo` cannot make external.
contract Derived is Middle {
    function foo() external override {}
}
