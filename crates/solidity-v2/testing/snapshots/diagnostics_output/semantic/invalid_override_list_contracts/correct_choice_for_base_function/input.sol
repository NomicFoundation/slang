// SPDX-License-Identifier: MIT
pragma solidity *;

interface IBase {
    function foo() external view;
}

contract Base is IBase {
    function foo() public view virtual override {}
}

interface IExt is IBase {}

contract Ext is IExt, Base {}

contract T {
    function foo() public view virtual {}
}

contract Impl is Ext, T {
    // Before 0.8.12 only the first 'foo' found through 'Ext' is overridden,
    // which is 'IBase.foo'. From 0.8.12 'Base.foo' is overridden too.
    function foo() public view override(IBase, Base, T) {}
}
