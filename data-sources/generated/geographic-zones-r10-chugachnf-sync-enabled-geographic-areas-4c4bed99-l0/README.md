# Geographic Zones - R10 ChugachNF (Sync Enabled) — Geographic Areas

WorldWideView Rust data-source package for `arcgis.4c4bed99bde2.l0`.

ArcGIS FeatureServer layer 'Geographic Areas' from 'Geographic Zones - R10 ChugachNF (Sync Enabled)'. This dataset displays the boundaries of the three geographic areas of the Chugach National Forest: Copper River Delta, Kenai Peninsula, and Prince William Sound. This dataset was used for geospatial analysis and/or cartographic production during the revision process of the USDA Forest Service, Chugach National Forest’s Land Management Plan. The dat

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4c4bed99bde244a6a191f0a7d7ae72fd
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Chugach_Boundary/FeatureServer
- Layer: `Geographic Areas` (`esriGeometryPolygon`)
- Owner: `ChugachNF`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
