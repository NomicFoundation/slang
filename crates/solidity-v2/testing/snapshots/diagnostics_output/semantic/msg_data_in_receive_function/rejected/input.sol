// SPDX-License-Identifier: MIT
pragma solidity *;

// A `receive` function reads `msg.data`, also in the argument of a modifier.
contract C {
    modifier takes(uint256) {
        _;
    }

    receive() external payable takes(msg.data.length) {
        require(msg.data.length == 0);
    }
}
