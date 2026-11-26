# Forecast Track — Forecast Position

WorldWideView Rust data-source package for `arcgis.10798ff57fc9.l0`.

ArcGIS FeatureServer layer 'Forecast Position' from 'Forecast Track'. This is the line that connects the forecast points and marks the expected path of the hurricane.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=10798ff57fc94841b98007a62d1db8c8
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Active_Hurricanes_v1/FeatureServer
- Layer: `Forecast Position` (`esriGeometryPoint`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
