# CMB Council Assets — Signage

WorldWideView Rust data-source package for `arcgis.3480f37df39d.l0`.

ArcGIS FeatureServer layer 'Signage' from 'CMB Council Assets'. This service contains all of the City of Moreton Bay commisioned asset's.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3480f37df39d4b4782196b1664ad723e
- Service: https://services-ap1.arcgis.com/152ojN3Ts9H3cdtl/arcgis/rest/services/CMB_Council_Assets/FeatureServer
- Layer: `Signage` (`esriGeometryPoint`)
- Owner: `moretonbaygis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
