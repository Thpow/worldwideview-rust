# Dorian NWS position track windfield — Forecast Position

WorldWideView Rust data-source package for `arcgis.5cc5f6ed9b68.l0`.

ArcGIS FeatureServer layer 'Forecast_Position' from 'Dorian_NWS_position_track_windfield'. This layer describes the observed path, forecast track, and intensity of tropical cyclone activity (hurricanes, typhoons, cyclones) from the National Hurricane Center (NHC) and Joint Typhoon Warning Center (JTWC).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5cc5f6ed9b684e25b42cf83921be4e96
- Service: https://services1.arcgis.com/cc7nIINtrZ67dyVJ/arcgis/rest/services/Dorian_NWS_position_track_windfield/FeatureServer
- Layer: `Forecast_Position` (`esriGeometryPoint`)
- Owner: `Hurricane_Dorian`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
