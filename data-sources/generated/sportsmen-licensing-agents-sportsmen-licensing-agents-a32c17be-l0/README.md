# Sportsmen Licensing Agents

WorldWideView Rust data-source package for `arcgis.a32c17bef968.l0`.

ArcGIS FeatureServer layer 'Sportsmen_Licensing_Agents' from 'Sportsmen Licensing Agents'. This layer provides the locations of sportsmen license vendors (town clerks and retail agents) in the state of Connecticut. Recommended zoom scales 1:5,000 - 1:500,000.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a32c17bef96842edb4d7e8de420d0d85
- Service: https://services1.arcgis.com/FjPcSmEFuDYlIdKC/arcgis/rest/services/Sportsmen_Licensing_Agents/FeatureServer
- Layer: `Sportsmen_Licensing_Agents` (`esriGeometryPoint`)
- Owner: `Jacque.Benway_CTDEEP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
