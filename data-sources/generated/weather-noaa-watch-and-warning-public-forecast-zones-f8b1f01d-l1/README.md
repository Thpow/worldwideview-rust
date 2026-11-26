# Weather - NOAA Watch and Warning — Public Forecast Zones

WorldWideView Rust data-source package for `arcgis.f8b1f01dc1c9.l1`.

ArcGIS FeatureServer layer 'Public Forecast Zones' from 'Weather - NOAA Watch and Warning'. This item contains National Weather Service warnings, watches, and advisories with a focus on weather forecast offices covering Louisiana. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f8b1f01dc1c94eb495bdbc02ffb94572
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NWS_Watches_Warnings_v1/FeatureServer
- Layer: `Public Forecast Zones` (`esriGeometryPolygon`)
- Owner: `austin_dixoncivildefense`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
