# Sea Ice Extents — January 2015

WorldWideView Rust data-source package for `arcgis.a9c8dc4d04a4.l1`.

ArcGIS FeatureServer layer 'January 2015' from 'Sea_Ice_Extents'. Arctic Sea Ice Index

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a9c8dc4d04a4483b9ae2517e2ff2dd40
- Service: https://services1.arcgis.com/cc7nIINtrZ67dyVJ/arcgis/rest/services/Sea_Ice_Extents/FeatureServer
- Layer: `January 2015` (`esriGeometryPolygon`)
- Owner: `nga_arctic_summit`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
