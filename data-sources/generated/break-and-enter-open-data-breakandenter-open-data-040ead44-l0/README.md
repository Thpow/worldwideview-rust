# Break and Enter Open Data

WorldWideView Rust data-source package for `arcgis.040ead448df2.l0`.

ArcGIS FeatureServer layer 'BREAKANDENTER_OPEN_DATA' from 'Break and Enter Open Data'. Break and Enter occurrences by reported date.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=040ead448df2412da252cfbb532e77ac
- Service: https://services.arcgis.com/S9th0jAJ7bqgIRjw/arcgis/rest/services/Break_and_Enter_Open_Data/FeatureServer
- Layer: `BREAKANDENTER_OPEN_DATA` (`esriGeometryPoint`)
- Owner: `TorontoPoliceService`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
