# Helicopter Water Drops (CAL FIRE Aircraft ONLY) — Drop Points

WorldWideView Rust data-source package for `arcgis.249b15882d5d.l0`.

ArcGIS FeatureServer layer 'Drop Points' from 'Helicopter Water Drops (CAL FIRE AIRCRAFT ONLY)'. Helicopter drop sites points + lines based on TracPlus data. BETA. ONLY SHOWS CAL FIRE AIRCRAFT. NOT THE COMPLETE PICTURE!

- ArcGIS item: https://www.arcgis.com/home/item.html?id=249b15882d5d40ad9ed2c6de7e6ebe8d
- Service: https://services1.arcgis.com/jUJYIo9tSA7EHvfZ/arcgis/rest/services/Helicopter_Water_Drops_(CAL_FIRE_AIRCRAFT_ONLY)/FeatureServer
- Layer: `Drop Points` (`esriGeometryPoint`)
- Owner: `ITS.GIS.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
