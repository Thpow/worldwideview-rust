# wgms-fog

WorldWideView Rust data-source package for `arcgis.c79affc7845d.l0`.

ArcGIS FeatureServer layer 'wgms-fog' from 'wgms-fog'. Feature layer for the WGMS Fluctuations of Glaciers (FoG) Browser. Initialized from the metadata summary for version 2026-02-10 of the FoG database and updated on a rolling basis with new versions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c79affc7845d4e9a885f65aa50c7380e
- Service: https://services1.arcgis.com/S1CsUOA0hPmVW39L/arcgis/rest/services/wgms-fog/FeatureServer
- Layer: `wgms-fog` (`esriGeometryPoint`)
- Owner: `giuz_wgms`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
