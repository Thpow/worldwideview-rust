# Shoreline to Road Setback 200ft

WorldWideView Rust data-source package for `arcgis.7899215887bf.l0`.

ArcGIS FeatureServer layer 'Shoreline_to_Road_Setback_200ft' from 'Shoreline to Road Setback 200ft'. The buffer is to be used to determine if new permits violate setback conditions. Permits may be allowed if the structure is on the mountain side of the road, even when it is within the 200 ft setback.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7899215887bf45c78f02c92972b98ffc
- Service: https://services5.arcgis.com/ugcD1wqDyNIfJ9ce/arcgis/rest/services/Shoreline_to_Road_Setback_200ft/FeatureServer
- Layer: `Shoreline_to_Road_Setback_200ft` (`esriGeometryPolygon`)
- Owner: `Joseph.Meredith_ASDOC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
