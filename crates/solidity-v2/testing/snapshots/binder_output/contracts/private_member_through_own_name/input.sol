pragma solidity *;

// A contract's name does not reach its private members, not even from within
// the contract. Naming one through it is reported, but the reference still
// points at it.
contract A {
    uint256 private p;

    function f() public view {
        A.p;
    }
}
