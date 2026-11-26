# Turbines — Turbines Export

WorldWideView Rust data-source package for `arcgis.5811fa3f5cc9.l0`.

ArcGIS FeatureServer layer 'Turbines_Export' from 'Turbines'. A layer showing all wind turbines approved in the East Riding with application details.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5811fa3f5cc94db9bdaa63e0b64dcac7
- Service: https://services6.arcgis.com/Qptn479QktK11k72/arcgis/rest/services/Turbines/FeatureServer
- Layer: `Turbines_Export` (`esriGeometryPoint`)
- Owner: `owen.robinson_eastriding`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
