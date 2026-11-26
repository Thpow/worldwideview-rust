# EGP - WildFireSA - VIIRS Satellite IR Detects — VIIRS Centroids

WorldWideView Rust data-source package for `arcgis.146d9c4bdd90.l0`.

ArcGIS FeatureServer layer 'VIIRS_Centroids' from 'EGP - WildFireSA - VIIRS Satellite IR Detects'. Hourly updated heat detection data from VIIRS (375 m). Heat detections centroids are color-coded based on the time since detection. The data covers CONUS, Hawaii, Alaska, and Canada.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=146d9c4bdd90411a94c02c2a56fbc870
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/VIIRS_Heat_Detections/FeatureServer
- Layer: `VIIRS_Centroids` (`esriGeometryPoint`)
- Owner: `EGP_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
