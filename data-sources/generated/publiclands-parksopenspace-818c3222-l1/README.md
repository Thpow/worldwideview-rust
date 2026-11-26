# PublicLands — Parks Open Space

WorldWideView Rust data-source package for `arcgis.818c3222e393.l1`.

ArcGIS FeatureServer layer 'ParksOpenSpace' from 'PublicLands'. Public Lands with Protection Areas in Grand County, Colorado - updated April 2025

- ArcGIS item: https://www.arcgis.com/home/item.html?id=818c3222e3934449bfe52e366ffa05e5
- Service: https://services1.arcgis.com/neOH9wP2I5x0qGmG/arcgis/rest/services/PublicLands/FeatureServer
- Layer: `ParksOpenSpace` (`esriGeometryPolygon`)
- Owner: `GrandCO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
