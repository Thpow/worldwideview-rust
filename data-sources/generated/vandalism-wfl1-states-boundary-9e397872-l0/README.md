# Vandalism — States boundary

WorldWideView Rust data-source package for `arcgis.9e3978729e8b.l0`.

ArcGIS FeatureServer layer 'States_boundary' from 'Vandalism_WFL1'. DOE data showing events where vandalism, cyber, theft has occurred on the electric grids in the USA

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9e3978729e8b4833af128df5618eda8c
- Service: https://services9.arcgis.com/vYmA5BYfaI6kS3IV/arcgis/rest/services/Vandalism_WFL1/FeatureServer
- Layer: `States_boundary` (`esriGeometryPolygon`)
- Owner: `ksb055_geo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
