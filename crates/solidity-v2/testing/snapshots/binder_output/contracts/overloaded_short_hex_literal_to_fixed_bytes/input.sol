pragma solidity *;

contract C {
    function f(bytes32 w, uint256 v) internal pure returns (uint256) {
        w;
        return v;
    }

    function f(bytes32 i, bytes32 w, uint256 v) internal pure returns (uint256) {
        i;
        w;
        return v;
    }

    // A hex literal shorter than 32 bytes still fits into `bytes32`, so the
    // call resolves to the two-parameter `f`.
    function g() external pure returns (uint256) {
        return f(hex"0102", 1);
    }
}
