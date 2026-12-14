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

contract Joined is Base, Middle {}

// `Joined` passes on the implemented `Base.m`, found first.
abstract contract Derived is Joined {
    modifier m() virtual override;
}
