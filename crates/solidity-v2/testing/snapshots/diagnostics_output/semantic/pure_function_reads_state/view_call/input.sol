// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function calls functions that read the state.
interface I {
    function external_() external view returns (uint256);
}

contract C {
    uint256 public x;

    function viewer() internal view returns (uint256) {
        return x;
    }

    function direct() public pure returns (uint256) {
        return viewer();
    }

    function external_(I i) public pure returns (uint256) {
        return i.external_();
    }

    function getter(C c) public pure returns (uint256) {
        return c.x();
    }

    function pointer(function() external view returns (uint256) f) public pure returns (uint256) {
        return f();
    }

    function withGas(I i) public pure returns (uint256) {
        return i.external_{gas: 1}();
    }

    function lowLevel(address a) public pure returns (bool success) {
        (success, ) = a.staticcall("");
    }
}
