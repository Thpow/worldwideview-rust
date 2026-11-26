# Oil & Gas Production and Well Data — Oil Well Locations

WorldWideView Rust data-source package for `arcgis.fb95d850185b.l1`.

ArcGIS FeatureServer layer 'Oil Well Locations' from 'Oil & Gas Production and Well Data'. To spatially display oil and gasl drill hole/well and production data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fb95d850185b4977b2bb221da7a4fe37
- Service: https://services.arcgis.com/CXYUMoYknZtf5Qr3/arcgis/rest/services/OGHistoricData/FeatureServer
- Layer: `Oil Well Locations` (`esriGeometryPoint`)
- Owner: `lmpatterson_NDOM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
