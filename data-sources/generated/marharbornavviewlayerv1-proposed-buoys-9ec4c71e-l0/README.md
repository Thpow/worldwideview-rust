# Mar Harbor Nav View Layer — Proposed Buoys

WorldWideView Rust data-source package for `arcgis.9ec4c71ecf71.l0`.

ArcGIS FeatureServer layer 'Proposed_Buoys' from 'MarHarborNavViewLayerV1'. Harbor Navigation Feature Service - Produced from Marine Nav app with the location of Buoys etc. Published to AGOL EU 18/05/2021

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9ec4c71ecf714831b8b1f29de6d14e35
- Service: https://services-eu1.arcgis.com/SEIHigRppeVyVssQ/arcgis/rest/services/MarHarborNavViewLayerV1/FeatureServer
- Layer: `Proposed_Buoys` (`esriGeometryPoint`)
- Owner: `WexGISStaff`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
