# Proposed Sites

WorldWideView Rust data-source package for `arcgis.092698e23296.l34`.

ArcGIS FeatureServer layer 'Proposed_Sites' from 'Proposed_Sites'. Informal - proposed soil moisture monitoring sites.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=092698e232964465bcb14e1f54280caa
- Service: https://services2.arcgis.com/XSv3KNGfmrd1txPN/arcgis/rest/services/Proposed_Sites/FeatureServer
- Layer: `Proposed_Sites` (`esriGeometryPoint`)
- Owner: `jessica.wyse@ucalgary.ca_ucalgary`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
