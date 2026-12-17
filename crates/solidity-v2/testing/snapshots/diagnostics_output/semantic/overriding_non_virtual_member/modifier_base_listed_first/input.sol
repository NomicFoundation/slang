// SPDX-License-Identifier: MIT
pragma solidity *;

abstract contract Root {
    modifier m() virtual;
}

contract Base is Root {
    modifier m() override {
        _;
    }
}

abstract contract Middle is Root {}

contract Joined is Base, Middle {}

// `Joined` passes on `Base.m`, found first, which is not virtual.
contract Derived is Joined {
    modifier m() override {
        _;
    }
}
