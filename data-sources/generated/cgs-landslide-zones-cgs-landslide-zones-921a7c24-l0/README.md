# CGS Landslide Zones: CGS Landslide Zones

WorldWideView Rust data-source package for `arcgis.921a7c243d07.l0`.

ArcGIS FeatureServer layer 'CGS Landslide Zones' from 'CGS Landslide Zones'. The map is used by cities and counties to regulate development and by property owners selling property within areas where seismic hazard zones have been identified. Local governments can withhold development permits until geologic or soils investigations are conducted for specific sites and mitigation measures are incorporated into development plan

- ArcGIS item: https://www.arcgis.com/home/item.html?id=921a7c243d074fa081af2b9d19be0315
- Service: https://services2.arcgis.com/zr3KAIbsRSUyARHG/arcgis/rest/services/CGS_Landslide_Zones/FeatureServer
- Layer: `CGS Landslide Zones` (`esriGeometryPolygon`)
- Owner: `gis_cadoc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
