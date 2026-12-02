package pauli

import (
	"errors"
	"fmt"
)

// Sentinels identify error categories through errors.Is.
var (
	ErrInvalidInput   = errors.New("invalid input")
	ErrSizeMismatch   = errors.New("size mismatch")
	ErrNotSymplectic  = errors.New("the tableau is not symplectic")
	ErrParse          = errors.New("parse error")
	ErrBufferTooSmall = errors.New("buffer too small")
)

// InvalidInputError describes an invalid named input.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string {
	return fmt.Sprintf("invalid input %s: %s", e.Name, e.Reason)
}

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// SizeMismatchError describes an input with the wrong size.
type SizeMismatchError struct {
	Name            string
	Expected, Found int
}

func (e *SizeMismatchError) Error() string {
	return fmt.Sprintf("size of %s is %d, expected %d", e.Name, e.Found, e.Expected)
}

// Is reports whether target is ErrSizeMismatch.
func (e *SizeMismatchError) Is(target error) bool { return target == ErrSizeMismatch }

// NotSymplecticError describes a tableau that is not symplectic.
type NotSymplecticError struct{}

func (e *NotSymplecticError) Error() string { return "the tableau is not symplectic" }

// Is reports whether target is ErrNotSymplectic.
func (e *NotSymplecticError) Is(target error) bool { return target == ErrNotSymplectic }

// ParseError describes invalid text at a byte position.
type ParseError struct {
	Position int
	Reason   string
}

func (e *ParseError) Error() string {
	return fmt.Sprintf("parse error at byte %d: %s", e.Position, e.Reason)
}

// Is reports whether target is ErrParse.
func (e *ParseError) Is(target error) bool { return target == ErrParse }

// BufferTooSmallError describes insufficient output storage.
type BufferTooSmallError struct{ Needed, Found int }

func (e *BufferTooSmallError) Error() string {
	return fmt.Sprintf("output slice has length %d, needs %d", e.Found, e.Needed)
}

// Is reports whether target is ErrBufferTooSmall.
func (e *BufferTooSmallError) Is(target error) bool { return target == ErrBufferTooSmall }
