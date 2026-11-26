# Environmental Condition of Basins — Environmental Conditions of Basins

WorldWideView Rust data-source package for `arcgis.6a30e767ce33.l0`.

ArcGIS FeatureServer layer 'Environmental Conditions of Basins' from 'Environmental Condition of Basins'. Used to show low, medium and high quality environmental conditions, and is the basis for determining standards or modifications of standards related to aquatic areas, wetlands complexes and RA zone clearing limits.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6a30e767ce3347cd9ab9a29e657b7ef0
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/BASIN_CONDITION_AREA_237/FeatureServer
- Layer: `Environmental Conditions of Basins` (`esriGeometryPolygon`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
