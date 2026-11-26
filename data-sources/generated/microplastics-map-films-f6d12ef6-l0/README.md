# Microplastics Map — Films

WorldWideView Rust data-source package for `arcgis.f6d12ef6c5e9.l0`.

ArcGIS FeatureServer layer 'Films' from 'Microplastics_Map'. Map showing Microplastics sampled in the Gulf

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f6d12ef6c5e9419dbcc19d2cbeb76066
- Service: https://services1.arcgis.com/5Gtv38l8677OspKm/arcgis/rest/services/Microplastics_Map/FeatureServer
- Layer: `Films` (`esriGeometryPoint`)
- Owner: `croninta`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
