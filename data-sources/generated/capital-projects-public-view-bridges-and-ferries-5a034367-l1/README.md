# Capital Projects Public View — Bridges and Ferries

WorldWideView Rust data-source package for `arcgis.5a0343671da1.l1`.

ArcGIS FeatureServer layer 'Bridges and Ferries' from 'Capital Projects Public View'. Marion County Public Works construction and Capital Improvement projects for the current construction season. Includes resurfacing, bridges and ferries, ADA, and emergency repairs. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5a0343671da14805a5dc90c815a884ca
- Service: https://services1.arcgis.com/sYGZnQPdJ0azuLyn/arcgis/rest/services/Resurfacing_2021_Public_View/FeatureServer
- Layer: `Bridges and Ferries` (`esriGeometryPoint`)
- Owner: `jill.ogden`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
