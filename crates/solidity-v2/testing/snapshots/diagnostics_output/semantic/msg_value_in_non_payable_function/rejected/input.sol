// SPDX-License-Identifier: MIT
pragma solidity *;

// Functions that a call reaches directly read `msg.value` without being
// `payable`.
contract C {
    uint256 x;

    constructor() {
        x = msg.value;
    }

    fallback() external {
        x = msg.value;
    }

    function public_() public {
        x = msg.value;
    }

    function external_() external view returns (uint256) {
        return msg.value;
    }
}
