# Police Districts — Police District A

WorldWideView Rust data-source package for `arcgis.0c6b834b5e06.l106`.

ArcGIS FeatureServer layer 'POLICE_DISTRICT_A' from 'Police Districts'. This dataset should be used as a reference to locate the various Denver Police Districts found within the boundaries of the City and County of Denver.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c6b834b5e064db3973d19589ba3ffaa
- Service: https://services1.arcgis.com/zdB7qR0BtYrg0Xpl/arcgis/rest/services/ODC_POLICE_DISTRICT_A/FeatureServer
- Layer: `POLICE_DISTRICT_A` (`esriGeometryPolygon`)
- Owner: `The_City_and_County_of_Denver`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
