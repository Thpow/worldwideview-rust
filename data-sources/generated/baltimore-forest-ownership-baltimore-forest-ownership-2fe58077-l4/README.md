# Baltimore Forest Ownership

WorldWideView Rust data-source package for `arcgis.2fe58077d656.l4`.

ArcGIS FeatureServer layer 'Baltimore Forest Ownership' from 'Baltimore Forest Ownership'. Baltimore forest patch polygons by ownership category: Federal, State, Municipal, Commercial or Industrial, Institutional and Private Residential.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2fe58077d6564dd9a07126c85603feab
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Baltimore_Ownership_Parcels/FeatureServer
- Layer: `Baltimore Forest Ownership` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
