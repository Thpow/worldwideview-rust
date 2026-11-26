# Street Centerlines Authoritative

WorldWideView Rust data-source package for `arcgis.9b197c4ce0b3.l5`.

ArcGIS FeatureServer layer 'StreetCenterlines_Authoritative' from 'Street Centerlines Authoritative'. Overview The "Street Centerlines" shapefile for the City of Portland, Texas, is a digital representation of the city's street network. This file contains the central lines of all streets within the city, providing essential data for transportation planning, navigation, and infrastructure management. Key Features Street Network Data: Contains line f

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9b197c4ce0b34fbab8d62550a2a060f1
- Service: https://services3.arcgis.com/DAf01WuIltSLujAv/arcgis/rest/services/StreetCenterlines_SNAPPED/FeatureServer
- Layer: `StreetCenterlines_Authoritative` (`esriGeometryPolyline`)
- Owner: `paul.wilkins_cityofportland`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
