# SoCal Historic Fires (2023) — So Cal Fires2023

WorldWideView Rust data-source package for `arcgis.95a7beefe1bf.l0`.

ArcGIS FeatureServer layer 'SoCalFires2023' from 'SoCal Historic Fires (2023)'. Provides a reasonable view of the spatial distribution of past large fires but is in no way complete. Due to missing perimeters (please see Use Limitations) this data should be used carefully for statistical analysis and reporting. Please contact the California Department of Forestry and Fire Protection’s Fire and Resource Assessment Program for a 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=95a7beefe1bf4439a69cf4f782f167e8
- Service: https://services.arcgis.com/hVnyNvwbpFFPDV5j/arcgis/rest/services/SoCalFires2023/FeatureServer
- Layer: `SoCalFires2023` (`esriGeometryPolygon`)
- Owner: `wybanp@pitzer.edu_claremont`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
