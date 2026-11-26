# Transmission Line 40km Buffer

WorldWideView Rust data-source package for `arcgis.701eeba044aa.l1542`.

ArcGIS FeatureServer layer 'Transmission_Line_40km_Buffer' from 'Transmission_Line_40km_Buffer'. These target buffer zones help identify suitable areas for wind farm development by considering factors such as wind speed, land use, topography, and distance from residential areas or protected zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=701eeba044aa44c1b14bf025eff9b13a
- Service: https://services-ap1.arcgis.com/s047i49VH0D2nqIM/arcgis/rest/services/Transmission_Line_40km_Buffer/FeatureServer
- Layer: `Transmission_Line_40km_Buffer` (`esriGeometryPolygon`)
- Owner: `mike@enhar.com.au`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
