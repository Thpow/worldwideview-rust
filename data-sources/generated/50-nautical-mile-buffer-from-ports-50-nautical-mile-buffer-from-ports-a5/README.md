# 50 Nautical Mile Buffer From Ports

WorldWideView Rust data-source package for `arcgis.a56e66d827c3.l4`.

ArcGIS FeatureServer layer '50 Nautical Mile Buffer From Ports' from '50_Nautical_Mile_Buffer_From_Ports'. This dataset is a 50nm buffer from Irish ports, and then clipped to Ireland's National Maritime Area. This buffer was used to set an upper limit on the distance that an area could be classified as an Offshore Renewable Energy Opportunity Area for wind farms during the National DMAP process.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a56e66d827c34e9dac0a38d139e44f50
- Service: https://services-eu1.arcgis.com/2zdLB7oo67wV4Ezg/arcgis/rest/services/50_Nautical_Mile_Buffer_From_Ports/FeatureServer
- Layer: `50 Nautical Mile Buffer From Ports` (`esriGeometryPolyline`)
- Owner: `pmarkey@marine.ie_ie_marine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
