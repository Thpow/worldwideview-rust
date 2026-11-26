# Lahar

WorldWideView Rust data-source package for `arcgis.9b6634fee849.l0`.

ArcGIS FeatureServer layer 'Lahar' from 'Lahar'. Provide information on lahars related to volcanic hazards in Washington State.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9b6634fee849453c885765a5e1901737
- Service: https://services8.arcgis.com/5K6vnOH0GkPyJs6A/arcgis/rest/services/Lahar/FeatureServer
- Layer: `Lahar` (`esriGeometryPolygon`)
- Owner: `SCorwin@PuyallupWA.gov_puyallup`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
