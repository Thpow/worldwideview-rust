# DAA Navaids

WorldWideView Rust data-source package for `arcgis.a9b2f8bbe2d2.l0`.

ArcGIS FeatureServer layer 'Navaids' from 'DAA Navaids'. Location and details of Navaids on Dublin Airport Campus as surveyed by OSi. Sourced from OSi IAA Database

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a9b2f8bbe2d24c6ba424a951aeb1a41f
- Service: https://services.arcgis.com/pMnvm7HXxTmNXxGi/arcgis/rest/services/DAANavaids/FeatureServer
- Layer: `Navaids` (`esriGeometryPoint`)
- Owner: `edoyle@esriuk.com_EsriIreland`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
