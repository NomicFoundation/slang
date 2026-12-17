// SPDX-License-Identifier: MIT
pragma solidity *;

interface IBase {
    function foo() external view;
}

abstract contract Base is IBase {
    function foo() public view virtual override;
}

abstract contract Middle is IBase, Base {}

// Before 0.8.12 `Middle` only passes on `IBase.foo`, from the base listed
// first, so from 0.8.8 `Derived.foo` needs no `override` specifier. From
// 0.8.12 it also passes on `Base.foo`, which needs the specifier.
contract Derived is Middle {
    function foo() public view {}
}
