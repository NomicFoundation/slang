// SPDX-License-Identifier: MIT
pragma solidity *;

abstract contract Root {
    function foo() public virtual;
}

contract Base is Root {
    function foo() public override {}
}

abstract contract Middle is Root {}

contract Joined is Base, Middle {}

// `Joined` passes on `Base.foo`, found first, which is not virtual.
contract Derived is Joined {
    function foo() public override {}
}
