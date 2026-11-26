# Quotas

WorldWideView Rust data-source package for `arcgis.b47ab1dd88dc.l0`.

ArcGIS FeatureServer layer 'Quotas' from 'Quotas'. Quotas points showing fishing quotas attributes for Irish fishing vessels.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b47ab1dd88dc4b06b3a76bb2c491715f
- Service: https://services3.arcgis.com/uriU7qOAwPJ7QHJ9/arcgis/rest/services/Quotas/FeatureServer
- Layer: `Quotas` (`esriGeometryPoint`)
- Owner: `dallaghan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
