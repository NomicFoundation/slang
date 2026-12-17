// SPDX-License-Identifier: MIT
pragma solidity *;

// An immutable with a number literal as value is still read when it is named
// through its contract.
contract C {
    uint256 internal immutable numberLiteral = 1;

    function plain() public pure returns (uint256) {
        return numberLiteral;
    }

    function qualified() public pure returns (uint256) {
        return C.numberLiteral;
    }
}
