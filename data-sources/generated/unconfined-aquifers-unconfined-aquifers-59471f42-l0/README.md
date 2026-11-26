# Unconfined Aquifers

WorldWideView Rust data-source package for `arcgis.59471f42af34.l0`.

ArcGIS FeatureServer layer 'UNCONFINED AQUIFERS' from 'UNCONFINED AQUIFERS'. This layer provides the boundaries of the groundwater bodies in the study area. The user is able to click on a layer in a location of interest and have access to data relevant to groundwater resources and drilling planning. Attributes are a compilation of data following a remote desk study conducted by Groundwater Relief, a UK based charity providi

- ArcGIS item: https://www.arcgis.com/home/item.html?id=59471f42af344a2897a59d0f81cbd7c5
- Service: https://services2.arcgis.com/gmEC1e2ecZnyynki/arcgis/rest/services/UNCONFINED_AQUIFERS/FeatureServer
- Layer: `UNCONFINED AQUIFERS` (`esriGeometryPolygon`)
- Owner: `orlaithtyrrell_GWR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
