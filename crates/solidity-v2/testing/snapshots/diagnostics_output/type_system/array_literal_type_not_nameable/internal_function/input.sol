// SPDX-License-Identifier: MIT
pragma solidity *;

// The nearest accepted input. An internal function has a function type name.

contract C {
    function g() internal pure returns (uint256) {
        return 1;
    }

    function f() public pure returns (uint256) {
        function () internal pure returns (uint256)[1] memory functions = [g];
        return functions[0]();
    }
}
