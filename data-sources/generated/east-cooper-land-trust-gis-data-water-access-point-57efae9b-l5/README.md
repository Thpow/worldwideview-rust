# east cooper land trust gis data — Water Access Point

WorldWideView Rust data-source package for `arcgis.57efae9b0a4e.l5`.

ArcGIS FeatureServer layer 'Water Access Point' from 'east_cooper_land_trust_gis_data'. The purpose of the East Cooper Connected Land Conservation Plan is to zoom out and take a regional look at our development and natural resources in the land between the Cooper and Santee Rivers.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=57efae9b0a4e422aa7e8ddc974dd5841
- Service: https://services1.arcgis.com/5Gtv38l8677OspKm/arcgis/rest/services/east_cooper_land_trust_gis_data/FeatureServer
- Layer: `Water Access Point` (`esriGeometryPoint`)
- Owner: `smithah`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
