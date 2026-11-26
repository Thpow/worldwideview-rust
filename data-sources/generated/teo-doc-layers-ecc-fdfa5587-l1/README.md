# TEO DOC Layers — ECC

WorldWideView Rust data-source package for `arcgis.fdfa5587862a.l1`.

ArcGIS FeatureServer layer 'ECC' from 'TEO_DOC_Layers'. Web Feature Services for Emergency/Event Activation for the TEO Department Operations Centre (DOC).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fdfa5587862a414fb5945cb5bb1deb37
- Service: https://services.arcgis.com/B7ZrK1Hv4P1dsm9R/arcgis/rest/services/TAS_EOC_Activation_Map/FeatureServer
- Layer: `ECC` (`esriGeometryPoint`)
- Owner: `TEOPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
