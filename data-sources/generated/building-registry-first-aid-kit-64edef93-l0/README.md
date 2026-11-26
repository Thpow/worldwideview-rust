# Building Registry — First Aid Kit

WorldWideView Rust data-source package for `arcgis.64edef931984.l0`.

ArcGIS FeatureServer layer 'First Aid Kit' from 'Building_Registry'. Layer containing all Emergency Fire Assests

- ArcGIS item: https://www.arcgis.com/home/item.html?id=64edef93198442cbabaa90535214b243
- Service: https://services8.arcgis.com/V9zL6jzLdVCgrx6S/arcgis/rest/services/Building_Registry/FeatureServer
- Layer: `First Aid Kit` (`esriGeometryPoint`)
- Owner: `matthewj_napierport`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
