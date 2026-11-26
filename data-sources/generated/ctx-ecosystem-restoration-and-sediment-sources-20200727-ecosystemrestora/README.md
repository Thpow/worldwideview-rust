# Ecosystem Restoration B2

WorldWideView Rust data-source package for `arcgis.61a754a22e61.l0`.

ArcGIS FeatureServer layer 'EcosystemRestoration_B2' from 'CTX - Ecosystem Restoration and Sediment Sources (20200727)'. ER Sites and their associated sediment sources

- ArcGIS item: https://www.arcgis.com/home/item.html?id=61a754a22e61489ab9950257909ebb7f
- Service: https://services5.arcgis.com/1Q69X8bhNiDzwAVJ/arcgis/rest/services/Ecosystem_Restoration_and_Sediment_Sources/FeatureServer
- Layer: `EcosystemRestoration_B2` (`esriGeometryPolygon`)
- Owner: `usace_kds`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
