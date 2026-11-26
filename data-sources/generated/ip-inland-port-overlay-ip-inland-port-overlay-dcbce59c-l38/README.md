# IP - Inland Port Overlay

WorldWideView Rust data-source package for `arcgis.dcbce59c0957.l38`.

ArcGIS FeatureServer layer 'IP - Inland Port Overlay' from 'IP Inland Port Overlay'. Inland Port Overlay District. See 21A.34.150. Imposes additional regulations on properties within the Inland Port area, the boundary of which is defined by the State of Utah. Source: City Mapworks Server, Feb 2022. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dcbce59c09574c9badebec348bcd5cf1
- Service: https://services.arcgis.com/mMBpeYj0vPFotzbe/arcgis/rest/services/IP_Inland_Port_Overlay/FeatureServer
- Layer: `IP - Inland Port Overlay` (`esriGeometryPolygon`)
- Owner: `daniel.echeverria_slcgov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
