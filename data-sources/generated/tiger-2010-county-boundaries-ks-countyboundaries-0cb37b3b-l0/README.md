# Tiger 2010 County Boundaries — KS County Boundaries

WorldWideView Rust data-source package for `arcgis.0cb37b3bb9e7.l0`.

ArcGIS FeatureServer layer 'KS_CountyBoundaries' from 'Tiger 2010 County Boundaries'. County boundary data, demographics not included. Data from Census MAF/TIGER database for use in a geographic information system (GIS) or for other geographic applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0cb37b3bb9e7499eafe1178c1b2911bb
- Service: https://services1.arcgis.com/q2CglofYX6ACNEeu/arcgis/rest/services/Kansas_County_Boundaries/FeatureServer
- Layer: `KS_CountyBoundaries` (`esriGeometryPolygon`)
- Owner: `KansasGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
