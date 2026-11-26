# Airports (webdownloads)

WorldWideView Rust data-source package for `arcgis.837cf0c82d5e.l0`.

ArcGIS FeatureServer layer 'Airports' from 'Airports'. Airport Locations from Open Data @ OurAirports

- ArcGIS item: https://www.arcgis.com/home/item.html?id=837cf0c82d5e4bac9da5323f1b9d52d3
- Service: https://services8.arcgis.com/noCZ2SM2C0rVag8y/arcgis/rest/services/Airports/FeatureServer
- Layer: `Airports` (`esriGeometryPoint`)
- Owner: `webdownloads`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
