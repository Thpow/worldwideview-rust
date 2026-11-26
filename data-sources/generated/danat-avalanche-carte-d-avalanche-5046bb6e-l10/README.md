# DANAT avalanche — Carte d'avalanche

WorldWideView Rust data-source package for `arcgis.5046bb6ec520.l10`.

ArcGIS FeatureServer layer 'Carte d'avalanche' from 'DANAT_avalanche'. Danger des avalanches / Gefahren Lawinen

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5046bb6ec52040c5850e28cdfb0f5a3c
- Service: https://services1.arcgis.com/rMlsWo8szOzlrpCq/arcgis/rest/services/DANAT_avalanche/FeatureServer
- Layer: `Carte d'avalanche` (`esriGeometryPolygon`)
- Owner: `CC_GEO_Publisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
