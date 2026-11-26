# Maine GeoLibrary Structure — Maine Armories GeoLibrary

WorldWideView Rust data-source package for `arcgis.5529aff69596.l0`.

ArcGIS FeatureServer layer 'Maine_Armories_GeoLibrary' from 'Maine_GeoLibrary_Structure'. Locations of Man-made Structures, using Maine Geolibrary data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5529aff695964d6aaea8e96cadfe4f68
- Service: https://services1.arcgis.com/RbMX0mRVOFNTdLzd/arcgis/rest/services/Maine_GeoLibrary_Structure/FeatureServer
- Layer: `Maine_Armories_GeoLibrary` (`esriGeometryPoint`)
- Owner: `MaineGIS_maine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
