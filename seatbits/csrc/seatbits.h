/* seatbits: a map of the taken seats in a hall. The library is fifteen years old and is
 * used by box offices in C. It can't be changed: Rust code has to work with it as is. */
#ifndef SEATBITS_H
#define SEATBITS_H

#include <stddef.h>
#include <stdint.h>

typedef struct sb_hall sb_hall;

/* Creates a rows × cols hall with all seats free. Rows and seats are numbered from 1.
 * Returns NULL if rows or cols is 0 or greater than 1000, or if memory ran out;
 * the reason is in sb_last_error(). Free with sb_free. */
sb_hall *sb_new(uint32_t rows, uint32_t cols);

/* Frees a hall. Passing NULL is allowed. Freeing the same hall twice is not. */
void sb_free(sb_hall *hall);

/* Takes a seat. 0: taken now, 1: was already taken, -1: no such seat
 * (the reason is in sb_last_error()). */
int sb_take(sb_hall *hall, uint32_t row, uint32_t col);

/* Writes the codes of the free seats (row * 1000 + col) to out in ascending order, at most
 * cap of them. Returns the total number of free seats, which may be greater than cap. out
 * may be NULL if cap is 0: that's how you find out how much room you need. */
size_t sb_free_seats(const sb_hall *hall, uint32_t *out, size_t cap);

/* The text of the last error. The string lives in a static buffer of the library and is
 * overwritten by the next error. The library is not thread-safe: a single hall and
 * sb_last_error must not be used from several threads at the same time. */
const char *sb_last_error(void);

#endif
