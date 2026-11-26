# DCR Parkways — Facilities

WorldWideView Rust data-source package for `arcgis.38fe6ecae783.l0`.

ArcGIS FeatureServer layer 'Facilities' from 'DCR Parkways'. DCR Parkways (see Description for caveats)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=38fe6ecae7834fb5a14e57f670048194
- Service: https://services1.arcgis.com/7iJyYTjCtKsZS1LR/arcgis/rest/services/Public_Priority_Viewer/FeatureServer
- Layer: `Facilities` (`esriGeometryPoint`)
- Owner: `DCRStateParks`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
