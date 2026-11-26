# Boat Reference Pts — Reference Points

WorldWideView Rust data-source package for `arcgis.b78f8becd814.l0`.

ArcGIS FeatureServer layer 'Reference Points' from 'BoatReferencePts'. This online map was created to assist in dissemination of Boat Hazard and related information of the functions and activities of the sheriff's department.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b78f8becd814438e9f143c6c119d47f7
- Service: https://services6.arcgis.com/ikurHvtarxfN6u3u/arcgis/rest/services/BoatReferencePts/FeatureServer
- Layer: `Reference Points` (`esriGeometryPoint`)
- Owner: `gis_valley_county_2016`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
