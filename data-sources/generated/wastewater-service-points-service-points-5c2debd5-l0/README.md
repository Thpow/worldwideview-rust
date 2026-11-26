# Wastewater Service Points

WorldWideView Rust data-source package for `arcgis.5c2debd50adb.l0`.

ArcGIS FeatureServer layer 'Service Points' from 'Wastewater Service Points'. This layer contains the Wastewater Service Points in the City of Round Rock.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5c2debd50adb43499b4254b5af6dcd64
- Service: https://services.arcgis.com/KaARkuoKF9vrGr3P/arcgis/rest/services/Wastewater_Service_Points/FeatureServer
- Layer: `Service Points` (`esriGeometryPoint`)
- Owner: `roundrockgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
