# Monthly Sea Ice Extent for 2021 — Sea Ice Extent 01-2022

WorldWideView Rust data-source package for `arcgis.b30e260428ee.l0`.

ArcGIS FeatureServer layer 'Sea Ice Extent 01-2022' from 'Monthly Sea Ice Extent for 2021_WFL1'. This map depicts sea ice extent for the Northern Hemisphere for the year 2021. Data is from the NSIDC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b30e260428ee4d7d9ea647a19e9d0cf8
- Service: https://services4.arcgis.com/QdHwhlbx61LR3TWb/arcgis/rest/services/Monthly_Sea_Ice_Extent_for_2021_WFL1/FeatureServer
- Layer: `Sea Ice Extent 01-2022` (`esriGeometryPolygon`)
- Owner: `tga_admin01`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
