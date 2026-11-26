# Watershed Protection: Watershed Protection

WorldWideView Rust data-source package for `arcgis.5c56852dec94.l100`.

ArcGIS FeatureServer layer 'Watershed Protection' from 'Watershed Protection'. Shows the watershed protection areas for the Little and Neuse Rivers.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5c56852dec94490f83d3bb4875db049a
- Service: https://services5.arcgis.com/q2nSlChj7QgGTANO/arcgis/rest/services/Watershed_Protection/FeatureServer
- Layer: `Watershed Protection` (`esriGeometryPolygon`)
- Owner: `WayneCountyNC-GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
