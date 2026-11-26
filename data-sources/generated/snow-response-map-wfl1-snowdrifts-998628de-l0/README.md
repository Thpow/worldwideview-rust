# Snow Response Map — Snowdrifts

WorldWideView Rust data-source package for `arcgis.998628deb4b1.l0`.

ArcGIS FeatureServer layer 'Snowdrifts' from 'Snow Response Map_WFL1'. Web map for Esri web course using Arcade in an ArcGIS Dashboard.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=998628deb4b144e8a17afd9ab606d700
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/Snow_Response_Map_WFL1/FeatureServer
- Layer: `Snowdrifts` (`esriGeometryPoint`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
