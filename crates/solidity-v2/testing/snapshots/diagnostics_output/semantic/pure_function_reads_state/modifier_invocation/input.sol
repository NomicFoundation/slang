// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function invokes modifiers that read the state.
contract C {
    uint256 x;

    modifier readsState() {
        require(x > 0);
        _;
    }

    modifier readsValue() {
        require(msg.value > 0);
        _;
    }

    modifier takes(uint256) {
        _;
    }

    function state() public pure readsState {}

    function value() internal pure readsValue {}

    function argument() public pure takes(x) {}
}
