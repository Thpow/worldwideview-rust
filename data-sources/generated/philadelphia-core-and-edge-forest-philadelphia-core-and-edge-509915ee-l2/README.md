# Philadelphia Core and Edge Forest — Philadelphia Core and Edge

WorldWideView Rust data-source package for `arcgis.509915ee1080.l29`.

ArcGIS FeatureServer layer 'Philadelphia_Core_and_Edge' from 'Philadelphia_Core_and_Edge_Forest'. This layer displays the core and edge forest patches related to the Urban Forest Patch Viewer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=509915ee1080449a97375bfd4ed73d87
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Philadelphia_Core_and_Edge/FeatureServer
- Layer: `Philadelphia_Core_and_Edge` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
