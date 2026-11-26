# CGS Seismic Hazards Program — CGS Landslide Zones

WorldWideView Rust data-source package for `arcgis.0860546963f1.l0`.

ArcGIS FeatureServer layer 'CGS Landslide Zones' from 'CGS Seismic Hazards Program: Landslide Zones'. The map is used by cities and counties to regulate development and by property owners selling property within areas where seismic hazard zones have been identified. Local governments can withhold development permits until geologic or soils investigations are conducted for specific sites and mitigation measures are incorporated into development plan

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0860546963f147c78db3da52cd7ee413
- Service: https://services2.arcgis.com/zr3KAIbsRSUyARHG/ArcGIS/rest/services/CGS_Landslide_Zones/FeatureServer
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
