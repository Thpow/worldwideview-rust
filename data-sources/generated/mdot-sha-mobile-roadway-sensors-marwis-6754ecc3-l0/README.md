# MDOT SHA Mobile Roadway Sensors — marwis

WorldWideView Rust data-source package for `arcgis.6754ecc318d2.l0`.

ArcGIS FeatureServer layer 'marwis' from 'MDOT SHA Mobile Roadway Sensors'. MDOT SHA Mobile Roadway Sensors

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6754ecc318d24b89bf8b06f5d5a0a73e
- Service: https://app-storm-sha-prod.azurewebsites.net/koop/marwis/rest/services/0/FeatureServer
- Layer: `marwis` (`esriGeometryPoint`)
- Owner: `MDOTSHA.GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
