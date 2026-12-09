// SPDX-License-Identifier: MIT
pragma solidity *;

interface IBase {
    function foo() external view;
}

contract Base is IBase {
    function foo() public view virtual {}
}

interface IExt is IBase {}

contract Ext is IExt, Base {}

// Before 0.8.12 `Ext` only passes on `IBase.foo`, found first through `IExt`,
// so from 0.8.8 `Impl.foo` needs no `override` specifier. From 0.8.12 it also
// passes on `Base.foo`, a contract function, which needs the specifier.
contract Impl is Ext {
    function foo() public view {}
}
