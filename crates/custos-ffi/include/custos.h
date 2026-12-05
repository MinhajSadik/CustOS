#pragma once

#include <stdbool.h>
#include <stdint.h>

#define CUSTOS_ABI_VERSION 1

typedef enum CustosStatus {
  CUSTOS_STATUS_OK = 0,
  CUSTOS_STATUS_INVALID_ARGUMENT = 1,
  CUSTOS_STATUS_NOT_FOUND = 2,
  CUSTOS_STATUS_INTERNAL = 3,
  CUSTOS_STATUS_PANIC = 4,
} CustosStatus;

typedef struct CustosSession CustosSession;

typedef void (*CustosProgressFn)(void *context, uint64_t visited_entries);

uint32_t custos_abi_version(void);

char *custos_build_info_json(void);

char *custos_host_facts_json(void);

char *custos_capabilities_json(void);

void custos_string_free(char *value);

enum CustosStatus custos_session_open(const char *state_directory,
                                      struct CustosSession **out_session,
                                      char **out_json);

void custos_session_free(struct CustosSession *session);

enum CustosStatus custos_session_view(const struct CustosSession *session, char **out_json);

enum CustosStatus custos_session_add_grant(const struct CustosSession *session,
                                           const char *path,
                                           char **out_json);

enum CustosStatus custos_session_revoke_grant(const struct CustosSession *session,
                                              int64_t grant_id,
                                              char **out_json);

enum CustosStatus custos_session_add_exclusion(const struct CustosSession *session,
                                               int64_t grant_id,
                                               const char *relative_path,
                                               char **out_json);

enum CustosStatus custos_session_remove_exclusion(const struct CustosSession *session,
                                                  int64_t exclusion_id,
                                                  char **out_json);

enum CustosStatus custos_session_add_class_exclusion(const struct CustosSession *session,
                                                     int64_t grant_id,
                                                     bool all_folders,
                                                     const char *kind,
                                                     char **out_json);

enum CustosStatus custos_session_remove_class_exclusion(const struct CustosSession *session,
                                                        int64_t exclusion_id,
                                                        char **out_json);

enum CustosStatus custos_session_clear_activity(const struct CustosSession *session,
                                                char **out_json);

enum CustosStatus custos_session_begin_scan(const struct CustosSession *session,
                                            int64_t grant_id,
                                            char **out_json);

enum CustosStatus custos_session_run_scan(const struct CustosSession *session,
                                          int64_t grant_id,
                                          uint64_t generation,
                                          CustosProgressFn progress,
                                          void *context,
                                          char **out_json);

enum CustosStatus custos_session_cancel_scan(const struct CustosSession *session, char **out_json);

enum CustosStatus custos_session_snapshot(const struct CustosSession *session,
                                          int64_t grant_id,
                                          char **out_json);

enum CustosStatus custos_session_plan(const struct CustosSession *session,
                                      int64_t grant_id,
                                      char **out_json);

enum CustosStatus custos_session_move(const struct CustosSession *session,
                                      int64_t grant_id,
                                      const char *finding_id,
                                      char **out_json);

enum CustosStatus custos_session_restore(const struct CustosSession *session,
                                         int64_t custody_item_id,
                                         char **out_json);

enum CustosStatus custos_session_list_custody(const struct CustosSession *session, char **out_json);
