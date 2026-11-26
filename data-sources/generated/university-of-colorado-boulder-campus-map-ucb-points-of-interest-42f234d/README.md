# University of Colorado Boulder Campus Map — UCB Points of Interest

WorldWideView Rust data-source package for `arcgis.42f234d08d87.l0`.

ArcGIS FeatureServer layer 'UCB Points of Interest' from 'University of Colorado Boulder Campus Map'. The University of Colorado Boulder campus map is created, updated and published by the CU CAD/GIS Office. It consists of twenty feature classes that make up the campus basic geography and is published primarily for use by the campus community. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=42f234d08d874cada6e93a419c78ab0a
- Service: https://services.arcgis.com/b3fMqPOmotX6SV4k/arcgis/rest/services/University_of_Colorado_Boulder_Campus_Map/FeatureServer
- Layer: `UCB Points of Interest` (`esriGeometryPoint`)
- Owner: `fmcad_ucboulder`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
