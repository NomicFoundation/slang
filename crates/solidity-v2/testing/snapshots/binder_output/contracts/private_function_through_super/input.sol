pragma solidity *;

// `super` does not reach a private function of a base. Naming one through it is
// reported, but the reference still points at the function.
contract A {
    function p() private {}
}

contract C is A {
    function f() public {
        super.p();
    }
}
