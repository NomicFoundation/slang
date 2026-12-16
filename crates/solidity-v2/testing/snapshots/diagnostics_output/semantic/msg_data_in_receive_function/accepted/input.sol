// SPDX-License-Identifier: MIT
pragma solidity *;

// Other functions can read `msg.data`, and so can a modifier that a `receive`
// function invokes.
contract C {
    modifier withData() {
        require(msg.data.length == 0);
        _;
    }

    receive() external payable withData {}

    fallback() external {
        require(msg.data.length > 0);
    }
}
