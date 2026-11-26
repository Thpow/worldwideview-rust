# Available Distribution Capacity

WorldWideView Rust data-source package for `arcgis.1e47a7a5a923.l0`.

ArcGIS FeatureServer layer 'AvailableDistributionCapacity' from 'Available Distribution Capacity'. This is a map of ‘firm substation capacity’ (determined by the local reliability criteria), minus the forecast peak demand at the Zone Substation level. Data mapped is for the relevant critical peak season (summer or winter) at each Zone Substation. Where a constraint occurs in both seasons, the season with the largest capacity shortfall over the t

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1e47a7a5a9234a99ade1cd14ba0ab44c
- Service: https://services1.arcgis.com/wfNKYeHsOyaFyPw3/arcgis/rest/services/AvailableDistributionCapacity/FeatureServer
- Layer: `AvailableDistributionCapacity` (`esriGeometryPolygon`)
- Owner: `geoscienceaustralia`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
