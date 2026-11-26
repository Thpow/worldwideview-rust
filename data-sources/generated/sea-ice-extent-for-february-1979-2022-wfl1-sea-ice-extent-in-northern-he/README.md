# Sea Ice Extent in Northern Hemisphere Feb 2022

WorldWideView Rust data-source package for `arcgis.01cbd88ea692.l1`.

ArcGIS FeatureServer layer 'Sea Ice Extent in Northern Hemisphere Feb 2022' from 'Sea Ice Extent for February_ 1979_2022_WFL1'. This map depicts the extent of sea ice during the month of February for every year from 1979-2022. Data is from the NSIDC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=01cbd88ea6924e53a446a18a9a9bbe86
- Service: https://services4.arcgis.com/QdHwhlbx61LR3TWb/arcgis/rest/services/Sea_Ice_Extent_for_February__1979_2022_WFL1/FeatureServer
- Layer: `Sea Ice Extent in Northern Hemisphere Feb 2022` (`esriGeometryPolygon`)
- Owner: `tga_admin01`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
