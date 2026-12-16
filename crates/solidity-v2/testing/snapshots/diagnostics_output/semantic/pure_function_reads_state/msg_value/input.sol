// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function reads `msg.value`, whether it can receive value or not.
contract C {
    function external_() public pure returns (uint256) {
        return msg.value;
    }

    function internal_() internal pure returns (uint256) {
        return msg.value;
    }
}
