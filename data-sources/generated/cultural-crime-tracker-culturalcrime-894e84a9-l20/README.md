# Cultural Crime Tracker — Cultural Crime

WorldWideView Rust data-source package for `arcgis.894e84a967ee.l20`.

ArcGIS FeatureServer layer 'CulturalCrime' from 'Cultural Crime Tracker'. This working document is intended to geolocate and log various high-profile crimes/incidents that normally would not be cataloged by traditional media sources. As this endeavor is highly subjective, choosing which data gets added to this layer will be challenging. However, first and foremost the main goal of this project will be to provide importan

- ArcGIS item: https://www.arcgis.com/home/item.html?id=894e84a967ee45dcae0b3db277949b68
- Service: https://services.arcgis.com/OeCRCKr7XFYQNdyJ/arcgis/rest/services/Cultural_Crime_Tracker/FeatureServer
- Layer: `CulturalCrime` (`esriGeometryPoint`)
- Owner: `s2underground_2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
