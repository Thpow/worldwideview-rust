# EWCO - NfC Social

WorldWideView Rust data-source package for `arcgis.f502a3720289.l0`.

ArcGIS FeatureServer layer 'EWCO_NfC_Social' from 'EWCO - NfC Social'. Spatial data supporting the England Woodland Creation Offer (EWCO) ‘Close to settlements’ Additional Contribution. This contribution is available where woodland creation will provide social and environmental benefits by being close to people.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f502a372028948f786ed686cde2b1006
- Service: https://services2.arcgis.com/mHXjwgl3OARRqqD4/arcgis/rest/services/EWCO_NfC_Social/FeatureServer
- Layer: `EWCO_NfC_Social` (`esriGeometryPolygon`)
- Owner: `mapping.geodata_forestry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
