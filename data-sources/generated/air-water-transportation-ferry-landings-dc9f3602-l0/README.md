# Air Water Transportation — Ferry Landings

WorldWideView Rust data-source package for `arcgis.dc9f360211e1.l0`.

ArcGIS FeatureServer layer 'Ferry Landings' from 'Air_Water_Transportation'. Geographic locations of air and water transporation. Inludes JFK and LaGuardia airports, NY heliports, and commercial, commuter and recreational ferry landings.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dc9f360211e14f329f70a0acdc6bd168
- Service: https://services1.arcgis.com/8cuieNI8NbqQZQVJ/arcgis/rest/services/Air_Water_Transporation/FeatureServer
- Layer: `Ferry Landings` (`esriGeometryPoint`)
- Owner: `nycem_adminpub`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
