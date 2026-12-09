pragma solidity *;

contract Metadata {
    function tokenURI(uint256) public view virtual returns (string memory) {
        return "";
    }
}

contract Ticket is Metadata {
    string public tokenURI;
}

contract Factory {
    // The getter takes no arguments, and overloads the inherited function,
    // so the call resolves to the getter.
    function f(Ticket ticket) external view returns (string memory) {
        return ticket.tokenURI();
    }
}
