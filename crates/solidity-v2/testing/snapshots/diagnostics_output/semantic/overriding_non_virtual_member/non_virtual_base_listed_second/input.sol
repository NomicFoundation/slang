// SPDX-License-Identifier: MIT
pragma solidity *;

abstract contract Root {
    function foo() public virtual;
}

contract Base is Root {
    function foo() public override {}
}

abstract contract Middle is Root {}

contract Joined is Middle, Base {}

// Before 0.8.12 `Joined` only passes on the virtual `Root.foo`, found first
// through `Middle`. From 0.8.12 it also passes on `Base.foo`, which is not
// virtual.
contract Derived is Joined {
    function foo() public override {}
}
