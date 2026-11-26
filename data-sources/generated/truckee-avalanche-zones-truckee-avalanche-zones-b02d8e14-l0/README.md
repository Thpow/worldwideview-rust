# Truckee Avalanche Zones

WorldWideView Rust data-source package for `arcgis.b02d8e147d53.l0`.

ArcGIS FeatureServer layer 'Truckee_Avalanche_Zones' from 'Truckee Avalanche Zones'. This layer details the avalanche hazard zones for the Town of Truckee in Nevada County, CA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b02d8e147d53400aadf3495aecbc3583
- Service: https://services1.arcgis.com/UvqJJ6GFv4u5BZQj/arcgis/rest/services/Truckee_Avalanche_Zones/FeatureServer
- Layer: `Truckee_Avalanche_Zones` (`esriGeometryPolygon`)
- Owner: `CountyofNevada`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
