// SPDX-License-Identifier: MIT
pragma solidity *;

abstract contract Root {
    modifier m() virtual;
}

contract Base is Root {
    modifier m() virtual override {
        _;
    }
}

abstract contract Middle is Root {}

contract Joined is Middle, Base {}

// `Joined` only passes on the unimplemented `Root.m`, found first through
// `Middle`. From 0.9.0 virtual modifiers are removed.
abstract contract Derived is Joined {
    modifier m() virtual override;
}
