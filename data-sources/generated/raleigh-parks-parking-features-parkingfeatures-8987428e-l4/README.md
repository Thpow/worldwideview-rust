# Raleigh Parks Parking Features: ParkingFeatures

WorldWideView Rust data-source package for `arcgis.8987428e31d4.l4`.

ArcGIS FeatureServer layer 'ParkingFeatures' from 'Raleigh Parks Parking Features'. Detailed dataset of parking amenities including bike racks, micromobility corrals and EV charging stations across Raleigh's parks and greenways. This should be considered the offical dataset for Raleigh Parks parking lot features.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8987428e31d44e83b035cfbf13267372
- Service: https://services.arcgis.com/v400IkDOw1ad7Yad/arcgis/rest/services/Parking_Features/FeatureServer
- Layer: `ParkingFeatures` (`esriGeometryPoint`)
- Owner: `RaleighPRCR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
