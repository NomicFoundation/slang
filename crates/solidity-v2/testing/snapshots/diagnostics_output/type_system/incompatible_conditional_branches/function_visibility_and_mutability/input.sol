// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function noReturn(uint256) internal pure returns (uint256) {
        return 0;
    }

    function blockReturn(uint256 amountIn) public view returns (uint256) {
        return amountIn + block.number;
    }

    // A pure function converts to a view one, and a public function named
    // internally has an internal function type, so both branches share
    // `function(uint256) view returns (uint256)`.
    function pick(bool disabled) internal pure returns (function(uint256) view returns (uint256)) {
        return disabled ? noReturn : blockReturn;
    }
}
