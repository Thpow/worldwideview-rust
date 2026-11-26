# Land Cover

WorldWideView Rust data-source package for `arcgis.91663ad7f144.l0`.

ArcGIS FeatureServer layer 'Land_Cover' from 'Land Cover'. Global land cover type, including Bare Earth, Boreal Forests, Deserts, High Altitude Grassland, Lakes, Mangroves, Mediterranean Forests, Rock and Ice, Swamp, Temperate Forests, Temperate Grasslands, Tropical Forests, and Tropical Grasslands.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=91663ad7f1444494900f7e1cf063bfe5
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/Land_Cover/FeatureServer
- Layer: `Land_Cover` (`esriGeometryPolygon`)
- Owner: `University_of_Minnesota`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
