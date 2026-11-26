# ACTGOV Urban Connectivity Blue Network Habitat Waterways and Creek Lines — Waterbodies

WorldWideView Rust data-source package for `arcgis.a7aae71eed55.l1`.

ArcGIS FeatureServer layer 'Waterbodies' from 'ACTGOV Urban Connectivity Blue Network Habitat Waterways and Creek Lines'. Persistent and non-persistent waterbodies in Urban Canberra that are potential riparian and aquatic habitat, derived from LiDAR and buffered hydrolines.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a7aae71eed554df1bcdc4b217a76e471
- Service: https://services1.arcgis.com/E5n4f1VY84i0xSjy/arcgis/rest/services/EHWCR_URB_Connectivity_Waterways_and_Creek_lines/FeatureServer
- Layer: `Waterbodies` (`esriGeometryPolygon`)
- Owner: `environment_ACTGOV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
