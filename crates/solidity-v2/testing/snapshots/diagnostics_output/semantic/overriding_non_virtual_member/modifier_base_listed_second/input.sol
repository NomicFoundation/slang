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

contract Joined is Middle, Base {}

// `Joined` only passes on the virtual `Root.m`, found first through `Middle`.
// From 0.9.0 virtual modifiers are removed.
contract Derived is Joined {
    modifier m() override {
        _;
    }
}
