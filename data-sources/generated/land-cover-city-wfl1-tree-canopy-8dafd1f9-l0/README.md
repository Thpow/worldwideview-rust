# Land Cover City_WFL1: Tree Canopy

WorldWideView Rust data-source package for `arcgis.8dafd1f9ed1f.l0`.

ArcGIS FeatureServer layer 'Tree Canopy' from 'Land Cover City_WFL1'. This feature layer maps land cover types for Los Angeles County at the City level. Land cover types include Tree Canopy, Shrub, Grass, Bare Soil, Building, Road/Railway, Other Paved Surface, and Water.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8dafd1f9ed1f4c02916b41a043371711
- Service: https://services6.arcgis.com/T3FSmui8zLfsD6P1/arcgis/rest/services/Land_Cover_City_WFL1/FeatureServer
- Layer: `Tree Canopy` (`esriGeometryPolygon`)
- Owner: `CURes@lmu.edu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
