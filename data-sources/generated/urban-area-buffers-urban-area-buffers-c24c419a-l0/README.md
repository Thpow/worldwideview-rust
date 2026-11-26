# Urban Area Buffers

WorldWideView Rust data-source package for `arcgis.c24c419abaf9.l0`.

ArcGIS FeatureServer layer 'Urban_Area_Buffers' from 'Urban_Area_Buffers'. A feature layer of 2017 urban areas (2010 U.S. Census) with land areas greater than or equal to 200 square kilometers, buffered to a minimum area of 8,000 square kilometers east of the 100th meridian. This map layer is associated with the Tree Atlas, a component of the Forest Ecosystem Atlas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c24c419abaf94b4bae29b411ca3a7a63
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Urban_Area_Buffers/FeatureServer
- Layer: `Urban_Area_Buffers` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
