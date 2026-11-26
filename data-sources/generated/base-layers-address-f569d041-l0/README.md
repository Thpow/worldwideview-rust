# base layers — Address (petronilamandeno)

WorldWideView Rust data-source package for `arcgis.f569d041ffcb.l0`.

ArcGIS FeatureServer layer 'Address' from 'base_layers'. A series of base layers to be used in various thematic maps for the NCFF CWPP community base map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f569d041ffcb478a8c297b6078c35da8
- Service: https://services5.arcgis.com/KS6joEEoa0G4EO56/arcgis/rest/services/base_layers/FeatureServer
- Layer: `Address` (`esriGeometryPoint`)
- Owner: `petronilamandeno`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
