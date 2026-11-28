// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    using {f} for uint256;

    function f(uint256 self) internal pure returns (uint256) {
        return self;
    }

    function g(uint256 x) internal pure returns (uint256) {
        // The rejected function is not attached to the type.
        return x.f();
    }
}
