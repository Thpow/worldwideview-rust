# Ward and Precinct Map — Sub Precinct

WorldWideView Rust data-source package for `arcgis.46547e708410.l0`.

ArcGIS FeatureServer layer 'Sub Precinct' from 'Ward and Precinct Map'. This map shows the most up to date Ward and Precinct boundaries per Mass Census Bureau.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=46547e70841041b59d825a44f9a59f5b
- Service: https://services5.arcgis.com/M6UlcSwoCnDSnFGh/arcgis/rest/services/Ward_and_Precinct_Map/FeatureServer
- Layer: `Sub Precinct` (`esriGeometryPolygon`)
- Owner: `GISadmin_WestfieldMA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
