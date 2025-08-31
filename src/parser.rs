#![allow(dead_code)]

use nom::{
    branch::alt,
    bytes::complete::tag,
    character::{
        complete::{alpha1, alphanumeric0, digit1, multispace0},
        streaming::space1,
    },
    combinator::{map, value},
    multi::separated_list0,
    sequence::{delimited, pair, preceded, separated_pair, terminated},
    IResult, Parser,
};

use nom_locate::LocatedSpan;

use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Program(pub(crate) HashMap<String, Function>);
#[derive(Clone, Debug)]
pub struct Function(pub(crate) Vec<Command>);

#[derive(Clone, Debug)]
pub enum Parity {
    Left,
    Right,
}

#[derive(Clone, Debug)]
pub enum Command {
    Move(Parity),     // Makes Pointer go Left/Right
    Add(Parity),      // Value at Pointer plus value to the (Parity) of pointer
    Subtract(Parity), // Value at Pointer minus value to the (Parity) of pointer
    Clone(Parity),    // Clones value at pointer and puts it to the (Parity) of the pointer
    Swap(Parity),     // Swaps the value at pointer with the value to the (Parity) of the pointer
    Reverse,          // Reverses entire stack
    OutNumber,
    OutString,
    Equals,
    NotEquals,
    Set(u8),        // Puts number at the pointer to u8
    CallFn(String), // Call a function
}

pub enum ParseError {}
type Span<'a> = LocatedSpan<&'a str, String>;

pub fn parse_program(
    input: &str,
    filename: String,
) -> Result<Program, nom::Err<nom::error::Error<Span>>> {
    let input = Span::new_extra(input, filename);
    let (input, functions) = separated_list0(multispace0, function).parse(input)?;
    println!("{:?}", (input, &functions));
    Ok(Program(functions.into_iter().collect::<HashMap<_, _>>()))
}

fn identifier(input: Span) -> IResult<Span, String> {
    let (input, (head, tail)) = (alpha1, alphanumeric0).parse(input)?;
    let name = format!("{}{}", head, tail);
    Ok((input, name))
}

fn parity(input: Span) -> IResult<Span, Parity> {
    use Parity::*;

    alt((value(Left, tag("L")), value(Right, tag("R")))).parse(input)
}

fn command(input: Span) -> IResult<Span, Command> {
    use Command::*;
    use Parity::*;



    terminated(
        alt((
            value(Move(Left), tag("left")),
            value(Move(Right), tag("right")),
            value(Reverse, tag("reverse")),
            value(OutNumber, tag("out.num")),
            value(OutString, tag("out.str")),
            value(Equals, tag("eq")),
            value(NotEquals, tag("neq")),
            map(preceded(tag("add"), parity), |parity| Add(parity)),
            map(preceded(tag("sub"), parity), |parity| Subtract(parity)),
            map(preceded(tag("clone"), parity), |parity| Clone(parity)),
            map(preceded(tag("swap"), parity), |parity| Swap(parity)),
            map(
                preceded((tag("set"), space1), digit1),
                |value: LocatedSpan<&str, String>| {
                    Set(value.parse::<u8>().unwrap())
                }
            ),
            map(preceded(tag("call."), identifier), |ident| CallFn(ident)),
        )),
        tag(";"),
    ).parse(input)
}

fn function(input: Span) -> IResult<Span, (String, Function)> {
    separated_pair(
        identifier,
        multispace0,
        map(
            delimited(
                pair(tag("|"), multispace0),
                separated_list0(multispace0, command),
                pair(multispace0, tag("|")),
            ),
            |commands| Function(commands),
        ),
    )
    .parse(input)
}

/*
main|
     pop;
     0; `Puts 0 to stack
     98;
     inc;
     dec;
     pop;
     add;
     sub;
     call.functionTwo; `Call a function twice to do double the damage 😎
     call.functionTwo;
     256; `Errors out as this is above the int limit.
|
functionTwo|
     mult;
     div;
     mod;
     clone;
     switch;
     cloneup;
     reverse;
     len;
     out.num;
     out.str;
     eq;
     not;
 |
 */
