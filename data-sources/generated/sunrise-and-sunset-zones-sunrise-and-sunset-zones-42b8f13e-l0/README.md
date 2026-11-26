# Sunrise and Sunset Zones

WorldWideView Rust data-source package for `arcgis.42b8f13e4de5.l0`.

ArcGIS FeatureServer layer 'Sunrise and Sunset Zones' from 'Sunrise and Sunset Zones'. To inform hunters of legal shooting hours for their specific location within four separate zones of the state. These zones determine the legal hours for hunting big game, waterfowl, and upland game birds in Montana. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=42b8f13e4de545b2ab126400083602b1
- Service: https://services3.arcgis.com/Cdxz8r11hT0MGzg1/arcgis/rest/services/REFRNC_SUNRISE_SUNSET_ZONES/FeatureServer
- Layer: `Sunrise and Sunset Zones` (`esriGeometryPolygon`)
- Owner: `MtFishWildlifeParks`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
