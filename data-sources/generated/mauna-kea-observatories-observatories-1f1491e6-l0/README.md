# Mauna Kea Observatories

WorldWideView Rust data-source package for `arcgis.1f1491e637c0.l0`.

ArcGIS FeatureServer layer 'Observatories' from 'Mauna Kea Observatories'. A feature service containing the observatories found at Mauna Kea

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1f1491e637c04e12aebce8dec90b029a
- Service: https://services2.arcgis.com/D09jZplR1biTVYOE/arcgis/rest/services/Observatories/FeatureServer
- Layer: `Observatories` (`esriGeometryPoint`)
- Owner: `NornAdam`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
